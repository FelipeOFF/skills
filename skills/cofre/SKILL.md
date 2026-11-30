---
name: cofre
description: Guarda um segredo do 1Password num cofre dedicado e deixa um agente usá-lo sem pedir senha a cada vez, por uma Service Account só de leitura cujo token fica no Chaveiro do macOS. Também faz o git assinar commits por SSH com uma chave do cofre, sem pedir a digital. Use quando o usuário escrever /cofre <cofre> "op://...", pedir para "colocar a chave no cofre", "não pedir a senha toda hora" ou dar a um agente acesso a uma API key sem expor o valor, ou quando a assinatura de commit por SSH do 1Password pede a digital toda hora.
---

# cofre

Uso:
- `/cofre <cofre> "op://<cofre-origem>/<item>/[seção/]<campo>" [título]`: guarda um segredo no cofre.
- `/cofre <cofre>`: lista as chaves que o cofre tem e deixa todas prontas para o `cofre-run`.

- `/cofre <cofre> --escrita`: a Service Account do cofre passa a gravar também. Depois disso o agente nunca mais precisa da digital para ler ou gravar segredo nesse cofre (abaixo).
- `cofre-put <cofre> <item> [campo]` e `cofre-sync <cofre>`: segredo novo sem digital, direto no 1Password com a Service Account de escrita, ou pela fila no Chaveiro sem ela (abaixo).
- `/cofre <cofre> --ssh-sign [título]`: o git passa a assinar commits com uma chave SSH do cofre, sem pedir digital ao 1Password.

Exemplos: `/cofre Projeto_Infra "op://Personal/Minha API/credential"`, `/cofre Projeto_Infra` e `/cofre Git_Signing --ssh-sign`

## Assinar commits por SSH sem digital

Use quando o git assina pelo agente SSH do 1Password (`op-ssh-sign`) e cada commit pede a digital. Rode `sh "<pasta desta skill>/scripts/cofre.sh" "<cofre>" --ssh-sign ["<título>"]` (título padrão: `Git Signing`). O script:

1. cria o cofre, se não existir;
2. gera no cofre uma chave `SSH Key` ed25519 com o título, ou reaproveita a que já estiver lá. O CLI do 1Password não importa uma chave existente: para usar uma chave que já existe, mova o item para o cofre pelo app e rode de novo;
3. cria a Service Account só de leitura do cofre, se ainda não houver;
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
   Ele cria o cofre se não existir e reaproveita o que já existe com o mesmo nome. Depois copia o segredo para um item do cofre (atualiza se já houver um com o mesmo título), cria uma vez a Service Account só de leitura e guarda o token dela no Chaveiro.
   Se a referência já aponta para o próprio cofre (`op://<cofre>/<item>/<campo>`), nada é copiado: o script confere que o item existe, reaproveita a referência como está e dá à variável o nome do item.
2. O 1Password pode pedir a digital ou a senha nesta execução. É a única vez: depois, o acesso sai do Chaveiro sem pergunta.
3. Mostre ao usuário o que o script imprimiu: a variável, a referência `op://` nova, o template e o comando de uso.
4. Para usar o segredo depois, rode o comando dentro do `cofre-run`, que o script instala em `~/.local/bin`:
   ```sh
   cofre-run "<cofre>" -- <comando que lê $VARIAVEL>
   ```
   O template fica em `~/.config/cofre/<cofre-em-slug>.env.tpl` e guarda só referências `op://`, nunca valores. Chamar `/cofre` de novo para o mesmo cofre acrescenta a variável nova ao mesmo template.

## Service Account de escrita: o agente nunca mais pede a digital

Rode uma vez `sh "<pasta desta skill>/scripts/cofre.sh" "<cofre>" --escrita`. O 1Password pede a digital só nesta execução. O script cria a Service Account `cofre-<slug>-escrita`, com leitura e escrita só nesse cofre, troca o token do Chaveiro pelo dela e grava a marca `~/.config/cofre/<slug>.escrita`. Diga ao usuário para apagar no app (Desenvolvedor > Contas de serviço) a conta antiga `cofre-<slug>`, só de leitura: a CLI não apaga contas de serviço.

Com a marca, o `cofre-put` grava direto no 1Password pela Service Account (cria o item ou troca o campo, e confere o tamanho antes de terminar) e o `cofre-sync` usa a Service Account também. O `op` com a conta pessoal só volta a ser preciso para copiar um segredo de outro cofre (`/cofre <cofre> "op://Personal/..."`), porque a Service Account não lê fora do cofre dela.

Troca de segurança, que deve ser dita ao usuário: quem lê o Chaveiro do usuário pode também trocar ou apagar os segredos desse cofre, sem a digital. Para voltar ao só leitura, apague a conta `-escrita` no app, a marca e o item do Chaveiro, e rode `/cofre` de novo.

## Segredo novo sem digital: a fila no Chaveiro

Sem a Service Account de escrita, quando o app do 1Password não pode pedir a digital (a pessoa está longe, ou a sessão roda sozinha), segredo novo não entra no 1Password: a Service Account só lê. Ele vai para a fila do cofre, no Chaveiro do macOS:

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
- A Service Account vê só o cofre que ela criou. Para dar acesso a um segredo novo, rode `/cofre` de novo com o mesmo cofre.
- Para revogar: apague a Service Account `cofre-<cofre-em-slug>` (ou `cofre-<cofre-em-slug>-escrita`) no 1Password, a marca `~/.config/cofre/<slug>.escrita` e o item `op-service-account-<cofre-em-slug>` no Chaveiro. Com `--ssh-sign`, apague também a chave de assinatura no GitHub.
- No modo `--ssh-sign`, nunca leia a chave privada fora do `cofre-ssh-sign`, nem a grave em arquivo.

## Requisitos

macOS com o Chaveiro, 1Password CLI (`op`) com a integração do app ligada e um plano do 1Password com Service Accounts. Se o `op` disser que não há sessão ou não conseguir ler o app, o processo que roda o agente precisa de permissão do macOS para os dados de outros apps (Ajustes do Sistema → Privacidade e Segurança → Acesso Total ao Disco).
