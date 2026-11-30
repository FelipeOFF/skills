#!/bin/sh
# Copia um segredo do 1Password para um cofre dedicado, que um agente usa por uma
# Service Account guardada no Chaveiro do macOS. Depois disso nada pede senha.
#
# Uso: cofre.sh <cofre> <op://cofre/item/[seção/]campo> [título do item]
#      cofre.sh <cofre> --ssh-sign [título da chave]
#      cofre.sh <cofre> --escrita
#
# - Cofre que não existe é criado; cofre com o mesmo nome é reaproveitado.
# - Item com o mesmo título no cofre é atualizado, não duplicado.
# - Referência que já aponta para o próprio cofre é reaproveitada sem cópia; a
#   variável leva o nome do item.
# - A Service Account (só leitura no cofre) é criada uma vez e o token vai direto
#   para o Chaveiro. Nenhum valor secreto é impresso.
# - Com --escrita, a Service Account do cofre passa a gravar também: o cofre-put e o
#   cofre-sync gravam direto no 1Password, sem digital (pede a digital só esta vez).
# - Com --ssh-sign, o git passa a assinar commits com uma chave SSH do cofre, sem
#   pedir digital ao 1Password (cofre-ssh-setup.sh).
set -eu

script_dir="$(cd "$(dirname "$0")" && pwd)"

# Primeiro passo da instalação: a conta de serviço que o cofre usa (cofre-setup).
if [ "${1:-}" = "setup" ]; then
  shift
  bin_dir="${COFRE_BIN_DIR:-$HOME/.local/bin}"
  mkdir -p "$bin_dir"
  for b in cofre-run cofre-put cofre-sync cofre-setup cofre-ssh-sign; do install -m 0755 "$script_dir/$b" "$bin_dir/$b"; done
  [ $# -ge 1 ] || { echo "cofre: setup precisa da variável, da referência op:// ou de --create (veja SKILL.md)" >&2; exit 2; }
  exec sh "$script_dir/cofre-setup" "$@"
fi
# Com só o cofre: lista as chaves dele e regera o template com todas.
if [ $# -eq 1 ]; then
  exec python3 "$script_dir/cofre-list.py" "$1"
fi
if [ "${2:-}" = "--ssh-sign" ]; then
  exec sh "$script_dir/cofre-ssh-setup.sh" "$1" "${3:-}"
fi
if [ "${2:-}" = "--escrita" ]; then
  vault="$1"
  . "$script_dir/cofre-lib.sh"
  ensure_vault
  ensure_write_service_account
  mkdir -p "$bin_dir"
  for b in cofre-run cofre-put cofre-sync cofre-setup; do install -m 0755 "$script_dir/$b" "$bin_dir/$b"; done
  exit 0
fi
[ $# -ge 2 ] || { echo "cofre: uso: cofre.sh <cofre> [<op://...> [título] | --ssh-sign [título] | --escrita]" >&2; exit 2; }
vault="$1"
ref="$2"
title="${3:-}"
. "$script_dir/cofre-lib.sh"

case "$ref" in
  op://*/*/*) ;;
  *) die "a referência precisa ter o formato op://<cofre>/<item>/<campo>" ;;
esac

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

# 1. Cofre
ensure_vault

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

# 3. Service Account só de leitura.
ensure_service_account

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
for b in cofre-run cofre-put cofre-sync cofre-setup; do install -m 0755 "$script_dir/$b" "$bin_dir/$b"; done

echo "cofre: pronto"
echo "  variável:  $env_name"
echo "  referência: $tpl_ref"
echo "  template:  $tpl"
echo "  uso:       cofre-run \"$vault\" -- <comando que lê \$$env_name>"
