# cofre

Deixa um agente (Claude Code, Codex, Grok) ler e gravar segredos do 1Password sem pedir a digital, por uma conta de serviço (Service Account) do 1Password cujo token fica no Chaveiro do macOS. Também faz o git assinar commits por SSH com uma chave guardada num cofre, sem digital.

## Instalar

```sh
npx skills add FelipeOFF/skills --skill cofre
```

Requisitos: macOS, 1Password CLI (`op`) com a integração do app ligada, `jq` e um plano do 1Password com Service Accounts.

## Primeiro passo: `/cofre setup`

Depois de instalar, configure a conta de serviço que o cofre vai usar. Ela vale para todos os cofres que enxerga. O token vai para o Chaveiro (conta `cofre`, serviço `op-service-account`), e os scripts o leem só na hora do uso. A partir daí, nada mais pede a digital.

### Já tenho uma conta de serviço

Crie a conta no 1Password (Desenvolvedor > Contas de serviço), dê a ela os cofres que os agentes podem usar e guarde o token num item. Depois, uma vez:

```
/cofre setup op://<cofre>/<item>/credential
```

O 1Password pede a digital para ler o token. O campo vai como `credential` mesmo com o app em português.

Se o token estiver numa variável de ambiente, passe o nome dela, sem `$`:

```
/cofre setup OP_MAC_OS_SERVICE_ACCOUNT
```

A variável só precisa existir no shell desse comando. Não a exporte no `.zshrc`: ela iria para todo processo que você roda, inclusive os scripts dos pacotes do npm, e o `op read` dela pediria a digital a cada terminal novo.

### Não tenho uma conta de serviço

```
/cofre setup
```

O agente lista os seus cofres e pergunta quais liberar. Ele também oferece criar um cofre novo e pergunta o nome. Depois cria a conta `cofre` com leitura e escrita nesses cofres e guarda o token. A digital entra só nesse passo.

### Depois do setup

| Comando | O que faz |
|---|---|
| `/cofre setup --add <cofre>` | libera mais um cofre. O 1Password não muda os cofres de uma conta já criada, então o setup cria uma conta nova com os cofres de hoje mais o novo e troca o token. Apague a conta anterior no app. |
| `cofre-setup --status` | lista os cofres que a conta enxerga |
| `cofre-run <cofre> -- <comando>` | roda o comando com os segredos do cofre no ambiente |
| `<gerador> \| cofre-put <cofre> <item> [campo]` | grava um segredo vindo do stdin, direto no 1Password, conferido |
| `/cofre <cofre>` | lista as chaves do cofre e monta o template do `cofre-run` |
| `/cofre <cofre> "op://Personal/<item>/<campo>"` | copia um segredo de um cofre que a conta não enxerga (pede a digital) |
| `/cofre <cofre> --ssh-sign` | o git passa a assinar commits com uma chave SSH do cofre |

## Segurança

- Quem conseguir ler o seu Chaveiro lê e altera todos os cofres da conta, sem a digital, e assina commits como você. Dê à conta só os cofres que os agentes precisam, nunca o `Personal`.
- O token nunca vai para arquivo, argumento de processo, variável do shell ou saída: os scripts o leem do Chaveiro e o passam só ao `op` daquele comando.
- Para revogar: revogue o token no 1Password e apague o item `op-service-account` (conta `cofre`) no Chaveiro.
