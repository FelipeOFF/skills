#!/bin/sh
# Copia um segredo do 1Password para um cofre dedicado, que um agente usa por uma
# Service Account guardada no Chaveiro do macOS. Depois disso nada pede senha.
#
# Uso: cofre.sh <cofre> <op://cofre/item/[seção/]campo> [título do item]
#
# - Cofre que não existe é criado; cofre com o mesmo nome é reaproveitado.
# - Item com o mesmo título no cofre é atualizado, não duplicado.
# - Referência que já aponta para o próprio cofre é reaproveitada sem cópia; a
#   variável leva o nome do item.
# - A Service Account (só leitura no cofre) é criada uma vez e o token vai direto
#   para o Chaveiro. Nenhum valor secreto é impresso.
set -eu

die() { echo "cofre: $*" >&2; exit 2; }

# Com só o cofre: lista as chaves dele e regera o template com todas.
if [ $# -eq 1 ]; then
  exec python3 "$(cd "$(dirname "$0")" && pwd)/cofre-list.py" "$1"
fi
[ $# -ge 2 ] || die "uso: cofre.sh <cofre> [<op://...> [título]]"
vault="$1"
ref="$2"
title="${3:-}"

case "$ref" in
  op://*/*/*) ;;
  *) die "a referência precisa ter o formato op://<cofre>/<item>/<campo>" ;;
esac
command -v op >/dev/null 2>&1 || die "1Password CLI (op) não encontrado"
command -v security >/dev/null 2>&1 || die "este script usa o Chaveiro do macOS (security)"

slug="$(printf '%s' "$vault" | tr '[:upper:]' '[:lower:]' | sed -E 's/[^a-z0-9]+/-/g; s/^-+//; s/-+$//')"
[ -n "$slug" ] || die "nome de cofre inválido: $vault"

path="${ref#op://}"
src_vault="$(printf '%s' "$path" | cut -d/ -f1)"
src_item="$(printf '%s' "$path" | cut -d/ -f2)"
field="$(basename "$path")"
env_name="$(printf '%s' "$field" | tr '[:lower:]' '[:upper:]' | sed -E 's/[^A-Z0-9]+/_/g; s/^_+//; s/_+$//')"
[ -n "$env_name" ] || env_name="SECRET"
title_given=1
[ -n "$title" ] || { title="$src_item"; title_given=0; }
source_note="Copiado de $ref"
same_vault=0
if [ "$src_vault" = "$vault" ]; then
  same_vault=1
  env_name="$(printf '%s' "$src_item" | tr '[:lower:]' '[:upper:]' | sed -E 's/[^A-Z0-9]+/_/g; s/^_+//; s/_+$//')"
  [ -n "$env_name" ] || env_name="SECRET"
fi

kc_account="cofre"
kc_service="op-service-account-$slug"
sa_name="cofre-$slug"
script_dir="$(cd "$(dirname "$0")" && pwd)"
bin_dir="${COFRE_BIN_DIR:-$HOME/.local/bin}"
tpl_dir="${COFRE_CONFIG_DIR:-$HOME/.config/cofre}"
tpl="$tpl_dir/$slug.env.tpl"

# 1. Cofre
if op vault get "$vault" >/dev/null 2>&1; then
  echo "cofre: cofre \"$vault\" já existe; reaproveitando"
else
  op vault create "$vault" --description "Segredos usados por agentes via Service Account $sa_name" >/dev/null
  echo "cofre: cofre \"$vault\" criado"
fi

# 2. Segredo: lido e gravado sem passar pela saída.
if [ "$same_vault" = 1 ]; then
  # O item já mora no cofre: não copia, só confere que a referência resolve.
  op item get "$src_item" --vault "$vault" >/dev/null 2>&1 \
    || die "o item \"$src_item\" não existe no cofre \"$vault\""
  value="$(op read "$ref")" || die "não consegui ler $ref"
  [ -n "$value" ] || die "a referência $ref está vazia"
  unset value
  tpl_ref="$ref"
  echo "cofre: item \"$src_item\" já está no cofre; reaproveitando, sem cópia"
else
  # Sem título explícito, um item de mesmo nome vindo de outra referência não é
  # sobrescrito: o segredo novo ganha um item próprio, com o nome do campo.
  if [ "$title_given" = 0 ] && op item get "$title" --vault "$vault" >/dev/null 2>&1; then
    existing_note="$(op item get "$title" --vault "$vault" --fields label=notesPlain 2>/dev/null || true)"
    [ "$existing_note" = "$source_note" ] || title="$src_item - $env_name"
  fi
  # A referência op:// só aceita letras, números, espaço, ponto, hífen e sublinhado.
  title="$(printf '%s' "$title" | sed -E 's/[^A-Za-z0-9 ._-]+/-/g')"
  value="$(op read "$ref")" || die "não consegui ler $ref"
  [ -n "$value" ] || die "a referência $ref está vazia"
  if op item get "$title" --vault "$vault" >/dev/null 2>&1; then
    op item edit "$title" --vault "$vault" "credential=$value" "notesPlain=$source_note" >/dev/null
    echo "cofre: item \"$title\" atualizado"
  else
    op item create --vault "$vault" --category "API Credential" --title "$title" \
      "credential[password]=$value" "notesPlain=$source_note" >/dev/null
    echo "cofre: item \"$title\" criado"
  fi
  unset value
  tpl_ref="op://$vault/$title/credential"
fi

# 3. Service Account só de leitura, criada uma vez; o token vai direto ao Chaveiro.
if security find-generic-password -a "$kc_account" -s "$kc_service" >/dev/null 2>&1; then
  echo "cofre: Service Account do cofre já está no Chaveiro"
else
  token="$(op service-account create "$sa_name" --vault "$vault:read_items" --raw)" \
    || die "não consegui criar a Service Account $sa_name (o plano do 1Password tem Service Accounts?)"
  security add-generic-password -a "$kc_account" -s "$kc_service" \
    -l "1Password Service Account $sa_name" -U -w "$token"
  unset token
  echo "cofre: Service Account \"$sa_name\" criada (só leitura em \"$vault\") e token salvo no Chaveiro"
fi

# 4. Template de ambiente com a referência (nunca o valor) e o comando cofre-run.
mkdir -p "$tpl_dir" "$bin_dir"
line="$env_name=\"$tpl_ref\""
if [ -f "$tpl" ] && grep -q "^$env_name=" "$tpl"; then
  tmp="$(mktemp)"
  grep -v "^$env_name=" "$tpl" > "$tmp" || true
  printf '%s\n' "$line" >> "$tmp"
  mv "$tmp" "$tpl"
else
  printf '%s\n' "$line" >> "$tpl"
fi
chmod 600 "$tpl"
install -m 0755 "$script_dir/cofre-run" "$bin_dir/cofre-run"

echo "cofre: pronto"
echo "  variável:  $env_name"
echo "  referência: $tpl_ref"
echo "  template:  $tpl"
echo "  uso:       cofre-run \"$vault\" -- <comando que lê \$$env_name>"
