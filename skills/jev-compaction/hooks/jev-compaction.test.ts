// Os testes do módulo de hooks, no ambiente em que o Claude Code o roda (`claude plugin test`):
// sem Node, sem processo e sem rede, com um executor falso no lugar de `$.process.run`.
import { describe, expect, test } from 'claude-code/testing';
import type { SessionMessage } from 'claude-code';

import {
  compactCommand,
  compactSession,
  decisionLogLines,
  RUN_TIMEOUT_MS,
  resolveHookConfig,
  shouldRequestCompaction,
  summarize,
  type Report,
  type RunInit,
  type Runner,
} from './jev-compaction.js';

const ROOT = '/plugins/jev-compaction';

function transcript(): SessionMessage[] {
  return [
    { role: 'user', text: 'Fix the failing test.', toolUses: [], handle: 'h0' },
    {
      role: 'assistant',
      text: '',
      toolUses: [{ tool_use_id: 'toolu_a', tool: 'Read', input: { file_path: 'a.ts' }, text: 'x' }],
      handle: 'h1',
    },
    {
      role: 'user',
      text: '',
      toolUses: [],
      toolResults: [{ tool_use_id: 'toolu_a', text: 'x', isError: false }],
      handle: 'h2',
    },
    { role: 'user', text: 'go ahead', toolUses: [], handle: 'h3' },
  ];
}

function report(overrides: Partial<Report> = {}): Report {
  return {
    format: 'native',
    applied: true,
    skipped: null,
    error: null,
    reductionRatio: 0.5,
    stats: {
      messagesBefore: 4,
      messagesAfter: 3,
      charsBefore: 100,
      charsAfter: 50,
      calls: 1,
      kept: 0,
      resultsDropped: 1,
      callsDropped: 0,
      pinned: 0,
      stateTokens: 42,
      stateStage: 'full',
      requests: 1,
      ms: 3,
    },
    decisions: [
      {
        id: 't1',
        tool: 'Read',
        keepCall: 0.9,
        keepResult: 0.1,
        action: 'drop_result',
        reason: 'result_dropped',
        toolUseId: 'toolu_a',
      },
    ],
    ...overrides,
  };
}

/** Um executor que grava o que recebeu e responde a saída dada. */
function runner(stdout: string, exitCode = 0, stderr = '') {
  const calls: { argv: readonly string[]; init?: RunInit }[] = [];
  const run: Runner = async (argv, init) => {
    calls.push({ argv, init });
    return { exitCode, stdout, stderr };
  };
  return { run, calls };
}

describe('configuração', () => {
  test('lê o userConfig e cai nos padrões', async () => {
    expect(resolveHookConfig({})).toEqual({
      compactAtPercent: 60,
      minReductionRatio: 0.25,
      model: 'jev-latest',
    });
    expect(
      resolveHookConfig({
        apiKey: 'k',
        keepThreshold: 0.3,
        maxStateTokens: 1000,
        model: 'jev-x',
        goal: 'g',
        compactAtPercent: 'no',
        truncateHeadChars: Number.NaN,
      }),
    ).toEqual({
      apiKey: 'k',
      goal: 'g',
      keepThreshold: 0.3,
      maxStateTokens: 1000,
      compactAtPercent: 60,
      minReductionRatio: 0.25,
      model: 'jev-x',
    });
  });

  test('o comando leva só as opções definidas', async () => {
    const config = resolveHookConfig({ keepThreshold: 0.3, preserveRecentMessages: 2, goal: 'a=b' });
    expect(compactCommand(ROOT, config)).toEqual([
      '/usr/bin/env',
      'bash',
      `${ROOT}/scripts/jev-compact`,
      '--format',
      'native',
      '--patch',
      '-q',
      '--model',
      'jev-latest',
      '--keep-threshold=0.3',
      '--preserve-recent=2',
      '--goal=a=b',
    ]);
  });
});

describe('compactSession', () => {
  test('a mensagem intacta volta como o objeto do engine', async () => {
    const messages = transcript();
    const rebuilt = { role: 'user', text: '', toolUses: [], toolResults: [] };
    const { run, calls } = runner(JSON.stringify({ messages: [0, 1, rebuilt, 3], report: report() }));

    const out = await compactSession(messages, { ...resolveHookConfig({}), apiKey: 'k' }, run, ROOT);

    expect(out.messages[0]).toBe(messages[0]);
    expect(out.messages[1]).toBe(messages[1]);
    expect(out.messages[2]).toEqual(rebuilt);
    expect(out.messages[3]).toBe(messages[3]);
    expect(out.report.decisions[0]?.toolUseId).toBe('toolu_a');
    expect(calls.length).toBe(1);
    expect(calls[0]?.init?.stdin).toBe(JSON.stringify(messages));
    expect(calls[0]?.init?.env).toEqual({ TYPESAFE_API_KEY: 'k' });
    expect(calls[0]?.init?.timeoutMs).toBe(RUN_TIMEOUT_MS);
  });

  test('sem chave, falha sem rodar nada', async () => {
    const { run, calls } = runner('{}');
    await expect(compactSession(transcript(), resolveHookConfig({}), run, ROOT)).rejects.toThrow(
      'TYPESAFE_API_KEY is not configured',
    );
    expect(calls.length).toBe(0);
  });

  test('a falha do Jev vira o erro da última linha do stderr', async () => {
    const { run } = runner('', 1, 'aviso\njev-compact: falha ao falar com o Jev: timeout\n');
    await expect(
      compactSession(transcript(), { ...resolveHookConfig({}), apiKey: 'k' }, run, ROOT),
    ).rejects.toThrow('falha ao falar com o Jev: timeout');
  });

  test('uma saída cortada ou estranha falha', async () => {
    const config = { ...resolveHookConfig({}), apiKey: 'k' };
    await expect(compactSession(transcript(), config, runner('{"messages":[0,').run, ROOT)).rejects.toThrow(
      'não é JSON',
    );
    await expect(compactSession(transcript(), config, runner('{"report":{}}').run, ROOT)).rejects.toThrow(
      'não tem messages',
    );
    const outside = JSON.stringify({ messages: [0, 9], report: report() });
    await expect(compactSession(transcript(), config, runner(outside).run, ROOT)).rejects.toThrow(
      'fora da entrada',
    );
  });
});

describe('log', () => {
  test('o resumo e as decisões', async () => {
    expect(summarize(report())).toBe(
      'redução de 50%; 1 resultados truncados; estado ~42 tokens (full) em 1 request(s)',
    );
    expect(decisionLogLines(report())).toEqual([
      'decisões: t1:Read:drop_result/call=0.90/result=0.10',
    ]);
    expect(decisionLogLines(report({ decisions: [] }))).toEqual(['decisões: (nenhuma)']);
  });
});

describe('turn.complete', () => {
  const base = { isInteractive: true, compacting: false, percent: 61, compactAtPercent: 60 };

  test('pede a compactação no limiar de uma sessão interativa', async () => {
    expect(shouldRequestCompaction(base)).toBe(true);
    expect(shouldRequestCompaction({ ...base, percent: 60 })).toBe(true);
    expect(shouldRequestCompaction({ ...base, percent: 59 })).toBe(false);
    expect(shouldRequestCompaction({ ...base, percent: undefined })).toBe(false);
  });

  test('não pede no headless nem com uma compactação em andamento', async () => {
    expect(shouldRequestCompaction({ ...base, isInteractive: false, percent: 99 })).toBe(false);
    expect(shouldRequestCompaction({ ...base, compacting: true, percent: 99 })).toBe(false);
  });
});
