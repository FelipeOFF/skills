---
name: cofre
description: Guarda um segredo do 1Password num cofre dedicado e deixa um agente usá-lo sem pedir senha a cada vez, por uma Service Account só de leitura cujo token fica no Chaveiro do macOS. Use quando o usuário escrever /cofre <cofre> "op://...", pedir para "colocar a chave no cofre", "não pedir a senha toda hora" ou dar a um agente acesso a uma API key sem expor o valor.
---

# cofre

Uso:
- `/cofre <cofre> "op://<cofre-origem>/<item>/[seção/]<campo>" [título]`: guarda um segredo no cofre.
- `/cofre <cofre>`: lista as chaves que o cofre tem e deixa todas prontas para o `cofre-run`.

Exemplos: `/cofre Projeto_Infra "op://Personal/Minha API/credential"` e `/cofre Projeto_Infra`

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

## Regras

- Nunca imprima, leia ou repasse o valor: nada de `op read`, `op item get --reveal`, `printenv`, `echo $VAR` ou `security find-generic-password -w` fora dos scripts da skill.
- Nunca peça o valor do segredo no chat. Se o usuário colar um, avise que ele ficou exposto e sugira girar a chave.
- A Service Account vê só o cofre que ela criou. Para dar acesso a um segredo novo, rode `/cofre` de novo com o mesmo cofre.
- Para revogar: apague a Service Account `cofre-<cofre-em-slug>` no 1Password e o item `op-service-account-<cofre-em-slug>` no Chaveiro.

## Requisitos

macOS com o Chaveiro, 1Password CLI (`op`) com a integração do app ligada e um plano do 1Password com Service Accounts. Se o `op` disser que não há sessão ou não conseguir ler o app, o processo que roda o agente precisa de permissão do macOS para os dados de outros apps (Ajustes do Sistema → Privacidade e Segurança → Acesso Total ao Disco).
