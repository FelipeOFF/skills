// O plugin do Claude Code: troca o resumo da compactação pelas mensagens originais, menos as
// tool calls e os resultados que o Jev diz que não importam mais. A compactação roda no
// binário Rust `jev-compact` (scripts/jev-compact), por `$.process.run`: o módulo de hooks roda
// sem Node e sem WebAssembly.
//
// O comportamento segue o hook do fast-jev-compaction 0.3.0: as mesmas opções, o mesmo limiar
// de redução e a mesma volta ao resumo nativo quando o Jev falha.

import type {
  On,
  PluginOptions,
  Register,
  SessionMessage,
  TurnCompleteInput,
} from 'claude-code';

/** O que `$.process.run` devolve. */
export type RunResult = { exitCode: number; stdout: string; stderr: string };

/** As opções de `$.process.run` que o hook usa. */
export type RunInit = { env?: Record<string, string>; stdin?: string; timeoutMs?: number };

/** A forma de `$.process.run`, para o hook rodar sem o engine nos testes. */
export type Runner = (argv: readonly string[], init?: RunInit) => Promise<RunResult>;

export type HookConfig = {
  apiKey?: string;
  goal?: string;
  keepThreshold?: number;
  preserveRecentMessages?: number;
  maxStateTokens?: number;
  maxRequestTokens?: number;
  truncateHeadChars?: number;
  compactAtPercent: number;
  minReductionRatio: number;
  model: string;
};

/** As estatísticas do relatório do `jev-compact`. */
export type Stats = {
  messagesBefore: number;
  messagesAfter: number;
  charsBefore: number;
  charsAfter: number;
  calls: number;
  kept: number;
  resultsDropped: number;
  callsDropped: number;
  pinned: number;
  stateTokens: number;
  stateStage: string;
  requests: number;
  ms: number;
};

/** A decisão sobre uma call. */
export type Decision = {
  id: string;
  tool: string;
  keepCall: number;
  keepResult: number;
  action: 'keep' | 'drop_result' | 'drop_call';
  reason: 'pinned' | 'kept' | 'result_dropped' | 'call_dropped';
  toolUseId?: string;
};

/** O relatório do `jev-compact`. */
export type Report = {
  format: string;
  applied: boolean;
  skipped: string | null;
  error: string | null;
  reductionRatio: number;
  stats: Stats;
  decisions: Decision[];
};

export type SessionCompaction = { report: Report; messages: SessionMessage[] };

const HOOK_DEFAULTS = { compactAtPercent: 60, minReductionRatio: 0.25, model: 'jev-latest' };

/** O prazo do `jev-compact`, que inclui o build da primeira execução: o teto do engine. */
export const RUN_TIMEOUT_MS = 600_000;

const NUMBER_FLAGS = [
  ['keepThreshold', '--keep-threshold'],
  ['preserveRecentMessages', '--preserve-recent'],
  ['maxStateTokens', '--max-state-tokens'],
  ['maxRequestTokens', '--max-request-tokens'],
  ['truncateHeadChars', '--truncate-head-chars'],
] as const;

function optionNumber(options: PluginOptions, key: string, fallback: number): number {
  const value = options[key];
  return typeof value === 'number' && Number.isFinite(value) ? value : fallback;
}

function optionString(options: PluginOptions, key: string): string | undefined {
  const value = options[key];
  return typeof value === 'string' && value.length > 0 ? value : undefined;
}

/** Lê os valores do `userConfig`; o que falta fica no padrão. */
export function resolveHookConfig(options: PluginOptions): HookConfig {
  const config: HookConfig = {
    compactAtPercent: optionNumber(options, 'compactAtPercent', HOOK_DEFAULTS.compactAtPercent),
    minReductionRatio: optionNumber(options, 'minReductionRatio', HOOK_DEFAULTS.minReductionRatio),
    model: optionString(options, 'model') ?? HOOK_DEFAULTS.model,
  };
  for (const [key] of NUMBER_FLAGS) {
    const value = options[key];
    if (typeof value === 'number' && Number.isFinite(value)) config[key] = value;
  }
  const apiKey = optionString(options, 'apiKey');
  if (apiKey) config.apiKey = apiKey;
  const goal = optionString(options, 'goal');
  if (goal) config.goal = goal;
  return config;
}

/** O comando que compacta: o lançador da skill, pelo bash, com as opções do plugin. */
export function compactCommand(root: string, config: HookConfig): string[] {
  const argv = ['/usr/bin/env', 'bash', `${root}/scripts/jev-compact`];
  argv.push('--format', 'native', '--patch', '-q', '--model', config.model);
  for (const [key, flag] of NUMBER_FLAGS) {
    const value = config[key];
    if (value !== undefined) argv.push(`${flag}=${String(value)}`);
  }
  if (config.goal) argv.push(`--goal=${config.goal}`);
  return argv;
}

/** A última linha não vazia do stderr: a mensagem de erro do `jev-compact`. */
function lastLine(text: string): string {
  const lines = text.split('\n').map((line) => line.trim()).filter(Boolean);
  return (lines[lines.length - 1] ?? '').replace(/^jev-compact: /, '');
}

/**
 * Roda o `jev-compact` sobre o transcript e remonta a lista para o engine: o índice de uma
 * mensagem intacta volta como o objeto original (com o `handle`), e a mensagem refeita vem por
 * extenso, sem `handle`. Lança quando falta a chave, o Jev falha ou a saída não é lida.
 */
export async function compactSession(
  messages: readonly SessionMessage[],
  config: HookConfig,
  run: Runner,
  root: string,
): Promise<SessionCompaction> {
  if (!config.apiKey) throw new Error('TYPESAFE_API_KEY is not configured');
  const result = await run(compactCommand(root, config), {
    stdin: JSON.stringify(messages),
    env: { TYPESAFE_API_KEY: config.apiKey },
    timeoutMs: RUN_TIMEOUT_MS,
  });
  if (result.exitCode !== 0) {
    throw new Error(lastLine(result.stderr) || `jev-compact saiu com ${result.exitCode}`);
  }
  let out: { messages?: unknown; report?: Report };
  try {
    out = JSON.parse(result.stdout);
  } catch {
    throw new Error(`a saída do jev-compact não é JSON (${result.stdout.length} caracteres)`);
  }
  if (!Array.isArray(out.messages) || !out.report) {
    throw new Error('a saída do jev-compact não tem messages e report');
  }
  const session = out.messages.map((entry): SessionMessage => {
    if (typeof entry === 'number') {
      const own = messages[entry];
      if (!Number.isInteger(entry) || own === undefined) {
        throw new Error(`o jev-compact devolveu a mensagem ${entry}, fora da entrada`);
      }
      return own;
    }
    if (entry && typeof entry === 'object') return entry as SessionMessage;
    throw new Error('o jev-compact devolveu uma entrada que não é índice nem mensagem');
  });
  return { report: out.report, messages: session };
}

function percent(ratio: number): string {
  return `${Math.round(ratio * 100)}%`;
}

/** Uma linha com a redução, as contagens por destino, o estado e os requests. */
export function summarize(report: Report): string {
  const { stats } = report;
  const parts = [
    stats.kept > 0 ? `${stats.kept} mantidas` : '',
    stats.resultsDropped > 0 ? `${stats.resultsDropped} resultados truncados` : '',
    stats.callsDropped > 0 ? `${stats.callsDropped} calls removidas` : '',
    stats.pinned > 0 ? `${stats.pinned} fixas` : '',
  ].filter(Boolean);
  return `redução de ${percent(report.reductionRatio)}; ${
    parts.join(', ') || 'sem tool calls'
  }; estado ~${stats.stateTokens} tokens (${stats.stateStage}) em ${stats.requests} request(s)`;
}

const UI_LOG_MAX_CHARS = 4096;

/** Uma entrada por call não fixa, com as duas probabilidades. */
export function decisionLog(report: Report): string {
  return report.decisions
    .filter((d) => d.reason !== 'pinned')
    .map(
      (d) =>
        `${d.id}:${d.tool}:${d.action}/call=${d.keepCall.toFixed(2)}/result=${d.keepResult.toFixed(2)}`,
    )
    .join(' ');
}

/** O log das decisões em linhas que cabem no log da interface. */
export function decisionLogLines(report: Report, maxChars: number = UI_LOG_MAX_CHARS): string[] {
  const entries = decisionLog(report).split(' ').filter(Boolean);
  if (entries.length === 0) return ['decisões: (nenhuma)'];
  const chunks: string[] = [];
  let current = '';
  for (const entry of entries) {
    const next = current ? `${current} ${entry}` : entry;
    if (current && next.length > maxChars - 24) {
      chunks.push(current);
      current = entry;
    } else current = next;
  }
  chunks.push(current);
  return chunks.map((chunk, index) =>
    chunks.length === 1 ? `decisões: ${chunk}` : `decisões (${index + 1}/${chunks.length}): ${chunk}`,
  );
}

async function getApiKey(
  $: {
    env: { get: (name: string) => Promise<string | undefined> };
    settings: { read: () => Promise<Readonly<Record<string, unknown>>> };
  },
  config: HookConfig,
): Promise<string | undefined> {
  if (config.apiKey) return config.apiKey;
  const fromEnv = await $.env.get('TYPESAFE_API_KEY');
  if (fromEnv) return fromEnv;
  const settings = await $.settings.read();
  const env = settings['env'];
  if (env && typeof env === 'object') {
    const value = (env as Record<string, unknown>)['TYPESAFE_API_KEY'];
    if (typeof value === 'string' && value) return value;
  }
  return undefined;
}

function notify(
  $: {
    ui: {
      log: (text: string) => void;
      toast: (text: string, options?: { timeoutMs?: number }) => void;
    };
  },
  text: string,
): void {
  $.ui.log(text);
  $.ui.toast(text, { timeoutMs: 15_000 });
}

/**
 * Se o `turn.complete` deve pedir a compactação. Fora de uma sessão interativa (`claude -p`, o
 * SDK, o app desktop), o engine recusa o `$.session.compact()` de um hook: ali quem compacta no
 * limiar é o próprio engine, com `CLAUDE_AUTOCOMPACT_PCT_OVERRIDE`, e passa pelo `session.compact`.
 */
export function shouldRequestCompaction(state: {
  isInteractive: boolean;
  compacting: boolean;
  percent: number | undefined;
  compactAtPercent: number;
}): boolean {
  return state.isInteractive && !state.compacting && (state.percent ?? 0) >= state.compactAtPercent;
}

export const register: Register = (on: On, options: PluginOptions) => {
  const configured = resolveHookConfig(options);
  let compacting = false;
  // Lido no session.start, que roda de novo a cada reload do módulo.
  let isInteractive = true;

  // Compila o binário cedo, se ele ainda não existe, para a primeira compactação não esperar.
  on('session.start', async ($, event, next) => {
    isInteractive = event.isInteractive;
    $.process
      .run(['/usr/bin/env', 'bash', `${$.plugin.root}/scripts/jev-compact`, '--version'], {
        timeoutMs: RUN_TIMEOUT_MS,
      })
      .then((result) => {
        if (result.exitCode !== 0) $.ui.log(`build do jev-compact falhou: ${lastLine(result.stderr)}`);
      })
      .catch((error: unknown) => {
        $.ui.log(`build do jev-compact falhou: ${error instanceof Error ? error.message : String(error)}`);
      });
    return next(event);
  });

  on('session.compact', async ($, event, next) => {
    try {
      const config = { ...configured, apiKey: await getApiKey($, configured) };
      const run: Runner = (argv, init) => $.process.run(argv, init);
      const { report, messages } = await compactSession(event.messages, config, run, $.plugin.root);
      for (const line of decisionLogLines(report)) $.ui.log(line);
      if (report.reductionRatio < config.minReductionRatio) {
        notify(
          $,
          `volta ao resumo nativo (abaixo do mínimo de ${percent(config.minReductionRatio)}: ${summarize(report)})`,
        );
        return next(event);
      }
      notify(
        $,
        `${messages.length}/${event.messages.length} mensagens mantidas, sem resumo (${summarize(report)})`,
      );
      return { messages };
    } catch (error) {
      notify($, `volta ao resumo nativo (${error instanceof Error ? error.message : String(error)})`);
      return next(event);
    }
  }).catch(async ($, event, next) => {
    // Com `next.called`, quem falhou foi o resumo nativo, que o engine já relata; o `next` aqui
    // devolve a mesma falha sem rodá-lo de novo. O resto também cai no resumo nativo.
    if (!next.called) $.ui.log('volta ao resumo nativo (erro inesperado no hook)');
    return next(event);
  });

  on('turn.complete', async ($, event: TurnCompleteInput, next) => {
    if (!isInteractive || compacting) return next(event);
    try {
      const { context } = await $.session.usage();
      const state = {
        isInteractive,
        compacting,
        percent: context.percent,
        compactAtPercent: configured.compactAtPercent,
      };
      if (!shouldRequestCompaction(state)) return next(event);
      compacting = true;
      await $.session.compact();
    } catch (error) {
      $.ui.log(`compactação automática pulada (${error instanceof Error ? error.message : String(error)})`);
    } finally {
      compacting = false;
    }
    return next(event);
  });
};
