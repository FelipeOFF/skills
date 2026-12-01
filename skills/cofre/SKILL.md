---
name: cofre
description: Deixa um agente ler e gravar segredos do 1Password sem pedir a digital, por uma conta de serviço (Service Account) cujo token fica no Chaveiro do macOS. O primeiro passo depois de instalar é /cofre setup. Também faz o git assinar commits por SSH com uma chave do cofre, sem digital. Use quando o usuário escrever /cofre setup, /cofre <cofre> "op://...", pedir para "colocar a chave no cofre", "não pedir a senha toda hora" ou dar a um agente acesso a uma API key sem expor o valor, ou quando a assinatura de commit por SSH do 1Password pede a digital toda hora.
---

# cofre

Uso:
- `/cofre setup [<VARIÁVEL> | op://... ]`: **primeiro passo depois de instalar.** Configura a conta de serviço que o cofre usa em todos os cofres dela (abaixo).
- `/cofre <cofre> "op://<cofre-origem>/<item>/[seção/]<campo>" [título]`: copia um segredo para o cofre.
- `/cofre <cofre>`: lista as chaves que o cofre tem e deixa todas prontas para o `cofre-run`.
- `cofre-run <cofre> -- <comando>`: roda o comando com os segredos do cofre no ambiente.
- `cofre-put <cofre> <item> [campo]`: grava um segredo novo vindo do stdin, direto no 1Password.
- `/cofre <cofre> --ssh-sign [título]`: o git passa a assinar commits com uma chave SSH do cofre, sem pedir digital ao 1Password.

Exemplos: `/cofre setup OP_MAC_OS_SERVICE_ACCOUNT`, `/cofre setup`, `/cofre Projeto_Infra "op://Personal/Minha API/credential"` e `/cofre MacOS --ssh-sign`

## Primeiro passo: `/cofre setup`

Uma conta de serviço do 1Password serve a todos os cofres que ela enxerga. O token dela vai para o Chaveiro do macOS (conta `cofre`, serviço `op-service-account`) e os scripts da skill o leem só na hora do uso. Depois do setup, ler e gravar segredo não pede mais a digital. Rode `sh "<pasta desta skill>/scripts/cofre.sh" setup <args>`, que instala os comandos em `~/.local/bin` e chama o `cofre-setup`:

- **O usuário já tem a conta.** Com o token numa variável de ambiente: `setup <NOME_DA_VARIÁVEL>` (o nome, sem `$`). Com o token num item do 1Password: `setup op://<cofre>/<item>/credential` (o id do campo é em inglês, mesmo com o app em português); o 1Password pede a digital uma vez. A variável só precisa existir no shell desse comando: diga ao usuário que não a exporte no `.zshrc`, porque ela iria para todo processo.
- **O usuário não tem a conta.** Rode `cofre-setup --list-vaults` (pede a digital) e pergunte, com as opções na tela, quais cofres liberar. Ofereça também criar um cofre novo e pergunte o nome. Depois rode `setup --create <cofre>... [--new <nome>]`: o script cria o cofre novo, se houver, e a conta `cofre` com leitura e escrita nesses cofres, e guarda o token. A digital entra só nesse passo.
- **Liberar mais um cofre depois:** `setup --add <cofre>`. O 1Password não muda os cofres de uma conta já criada, então o script cria uma conta nova com os cofres de hoje mais o novo e troca o token; diga ao usuário para apagar a anterior no app (Desenvolvedor > Contas de serviço). A conta de serviço não cria cofre.
- **Conferir:** `cofre-setup --status` lista os cofres que a conta enxerga. A lista também fica em `~/.config/cofre/conta.conf`, só com id e nome.

O setup confere o token antes de gravar, tira do Chaveiro os tokens antigos (um por cofre) dos cofres que a conta cobre e passa a chave de assinatura de commit a citar o cofre pelo id, para sobreviver a uma troca de nome. Mostre ao usuário os cofres que ele imprimiu.

Troca de segurança, que deve ser dita ao usuário: quem conseguir ler o Chaveiro dele lê e altera todos os cofres da conta, sem a digital. Por isso a conta enxerga só os cofres que os agentes precisam, nunca o `Personal`.

## Assinar commits por SSH sem digital

Use quando o git assina pelo agente SSH do 1Password (`op-ssh-sign`) e cada commit pede a digital. Rode `sh "<pasta desta skill>/scripts/cofre.sh" "<cofre>" --ssh-sign ["<título>"]` (título padrão: `Git Signing`). O script:

1. cria o cofre, se não existir;
2. gera no cofre uma chave `SSH Key` ed25519 com o título, ou reaproveita a que já estiver lá. O CLI do 1Password não importa uma chave existente: para usar uma chave que já existe, mova o item para o cofre pelo app e rode de novo;
3. usa a conta do `/cofre setup`, que precisa enxergar o cofre (senão, `setup --add <cofre>`); sem setup, cria a Service Account só de leitura do cofre, se ainda não houver;
4. instala o `cofre-ssh-sign` em `~/.local/bin` e grava `~/.config/cofre/ssh-sign.conf` (só o slug e a referência `op://`) e `ssh-sign.pub` (a chave pública);
5. faz uma assinatura de teste pela Service Account e confere com a chave pública;
6. só então ajusta o gitconfig global: `gpg.format=ssh`, `gpg.ssh.program=~/.local/bin/cofre-ssh-sign` e `user.signingkey=<chave pública>`, imprimindo os valores de antes.

O `cofre-ssh-sign` atende só o `-Y sign`: busca a chave pela Service Account, carrega por pipe num `ssh-agent` temporário (socket numa pasta privada em `/tmp`) e assina; o agente e a pasta somem no fim. A chave privada nunca toca o disco. Verificação (`-Y verify` e afins) vai direto para o `ssh-keygen`.

Depois, mostre a chave pública e o comando para cadastrá-la no GitHub como chave de assinatura (`gh ssh-key add ~/.config/cofre/ssh-sign.pub --type signing`, que pede o escopo `admin:ssh_signing_key`; sem ele, a pessoa roda `gh auth refresh -h github.com -s admin:ssh_signing_key`).

Troca de segurança, que deve ser dita ao usuário: sem a digital, qualquer processo do usuário que leia o Chaveiro consegue assinar commits como ele. Para voltar ao 1Password, reponha `gpg.ssh.program` com o `op-ssh-sign` e a chave anterior em `user.signingkey`.

## Só o cofre: listar e usar o que já existe

Com um argumento só, rode `sh "<pasta desta skill>/scripts/cofre.sh" "<cofre>"`. O script usa a Service Account do cofre, então não pede senha. Ele lista cada item com a variável de ambiente, o título e a origem, e regera o template com todos os itens, referenciados pelo ID (vale para qualquer título). Mostre a tabela ao usuário e use as variáveis com `cofre-run "<cofre>" -- <comando>`. Item sem campo secreto é listado e ignorado. Se a Service Account ainda não existir, o script pede para guardar um segredo primeiro.

## Guardar um segredo

## O que fazer

1. Rode o script da skill com os argumentos do usuário, entre aspas:
   ```sh
   sh "<pasta desta skill>/scripts/cofre.sh" "<cofre>" "<op://...>" ["<título>"]
   ```
   Ele cria o cofre se não existir e reaproveita o que já existe com o mesmo nome. Depois copia o segredo para um item do cofre (atualiza se já houver um com o mesmo título) e confere que a conta do `/cofre setup` enxerga o cofre; sem setup, cria uma vez a Service Account só de leitura do cofre e guarda o token dela no Chaveiro.
   Se a referência já aponta para o próprio cofre (`op://<cofre>/<item>/<campo>`), nada é copiado: o script confere que o item existe, reaproveita a referência como está e dá à variável o nome do item.
2. O 1Password pede a digital nesta execução, porque a cópia lê o cofre de origem pela conta pessoal (a conta de serviço não enxerga o `Personal`). Depois, o acesso sai do Chaveiro sem pergunta. Segredo que nasce de um comando ou de uma API não precisa disso: grave com o `cofre-put`.
3. Mostre ao usuário o que o script imprimiu: a variável, a referência `op://` nova, o template e o comando de uso.
4. Para usar o segredo depois, rode o comando dentro do `cofre-run`, que o script instala em `~/.local/bin`:
   ```sh
   cofre-run "<cofre>" -- <comando que lê $VARIAVEL>
   ```
   O template fica em `~/.config/cofre/<cofre-em-slug>.env.tpl` e guarda só referências `op://`, nunca valores. Chamar `/cofre` de novo para o mesmo cofre acrescenta a variável nova ao mesmo template.

## Gravar um segredo novo

```sh
<comando que gera ou recebe o valor> | cofre-put "<cofre>" <item> [campo]   # campo padrão: credential
```

Com a conta do `/cofre setup`, o `cofre-put` grava direto no 1Password por ela: cria o item ou troca o campo no item que já existe (pelo template JSON, nunca por argumento), confere o tamanho antes de terminar e acrescenta a referência ao template do cofre. Para obter um valor de uma API sem que ele apareça na conversa, faça a chamada e o `cofre-put` no mesmo pipe (ex.: `curl ... | jq -r .result.value | cofre-put ...`). Valor que só uma ferramenta do agente devolve (MCP, página) passa pela conversa: diga isso ao usuário e prefira girar o segredo depois.

Ao apagar um item do cofre, tire a linha dele do template `~/.config/cofre/<slug>.env.tpl`: um item citado que não existe derruba o `cofre-run` inteiro.

## Sem o setup: uma conta por cofre (modo antigo)

Antes do `/cofre setup`, cada cofre tinha a própria Service Account, só de leitura, no item `op-service-account-<slug>` do Chaveiro. Os scripts ainda aceitam esse modo quando não há a conta do setup:

- `/cofre <cofre> --escrita` troca a conta do cofre por uma de leitura e escrita (`cofre-<slug>-escrita`) e grava a marca `~/.config/cofre/<slug>.escrita`; com ela, o `cofre-put` grava direto.
- Sem conta que grave, o `cofre-put` põe o segredo na fila do Chaveiro, descrita abaixo.

O `/cofre setup` substitui os dois: ele tira do Chaveiro os tokens antigos dos cofres que a conta nova cobre, e as contas antigas devem ser apagadas no app.

## A fila no Chaveiro (sem conta que grave)

Sem uma conta que grave, quando o app do 1Password não pode pedir a digital, segredo novo não entra no 1Password. Ele vai para a fila do cofre, no Chaveiro do macOS:

```sh
<comando que gera ou recebe o valor> | cofre-put "<cofre>" <item> [campo]   # campo padrão: credential
```

- O valor entra só pelo stdin e vai ao Chaveiro pelo stdin do `security -i`: nunca é argumento de processo, arquivo ou saída. O índice `~/.config/cofre/<slug>.fila` guarda só `<item>/<campo>`.
- O `cofre-run` entrega a fila junto com o 1Password. Linha de template que aponta para `op://<cofre>/<item>/<campo>` de um item da fila sai do template e a variável vem do Chaveiro, então os templates já podem citar o item final. Sem `--env-file`, item da fila que nenhum template cita também entra, com o nome do item (campo `credential`) ou `<ITEM>_<CAMPO>`. Com `--env-file`, só o que o template cita.
- Quando a digital estiver disponível, `cofre-sync "<cofre>"` cria cada item no 1Password (API Credential, um campo por entrada), tira o segredo do Chaveiro e do índice e acrescenta a referência ao template. `--dry-run` só lista. Item que já existe no 1Password não é sobrescrito.
- Para obter um valor de uma API sem que ele apareça na conversa, faça a chamada e o `cofre-put` no mesmo pipe (ex.: `curl ... | jq -r .result.value | cofre-put ...`). Valor que só uma ferramenta do agente devolve (MCP, página) passa pela conversa: diga isso ao usuário e prefira girar o segredo depois.

Troca de segurança, que deve ser dita ao usuário: na fila, o segredo fica no Chaveiro do usuário, legível por qualquer processo dele, sem a digital; e não tem o histórico nem o compartilhamento do 1Password. Leve a fila ao 1Password assim que der.

## Regras

- Nunca imprima, leia ou repasse o valor: nada de `op read`, `op item get --reveal`, `printenv`, `echo $VAR` ou `security find-generic-password -w` fora dos scripts da skill.
- Nunca peça o valor do segredo no chat. Se o usuário colar um, avise que ele ficou exposto e sugira girar a chave.
- Nunca use o `op` com a conta pessoal do usuário para ler ou gravar segredo: ele pede a digital. Use os scripts da skill, que usam a conta de serviço. A conta pessoal só entra no setup e para copiar segredo de um cofre que a conta de serviço não enxerga.
- Nunca guarde o token na pasta da skill nem num arquivo de configuração: ele mora só no Chaveiro.
- Para revogar: revogue o token da conta no 1Password (Desenvolvedor > Contas de serviço) e apague o item `op-service-account` (conta `cofre`) no Chaveiro. Com `--ssh-sign`, apague também a chave de assinatura no GitHub.
- No modo `--ssh-sign`, nunca leia a chave privada fora do `cofre-ssh-sign`, nem a grave em arquivo.

## Requisitos

macOS com o Chaveiro, 1Password CLI (`op`) com a integração do app ligada e um plano do 1Password com Service Accounts. Se o `op` disser que não há sessão ou não conseguir ler o app, o processo que roda o agente precisa de permissão do macOS para os dados de outros apps (Ajustes do Sistema → Privacidade e Segurança → Acesso Total ao Disco).
