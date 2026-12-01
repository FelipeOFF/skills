# shellcheck shell=sh disable=SC2034,SC2154
# Partes comuns do cofre.sh e do cofre-ssh-setup.sh. Use com ". cofre-lib.sh"
# depois de definir $vault. Define slug, nomes da Service Account e caminhos.

die() { echo "cofre: $*" >&2; exit 2; }

command -v op >/dev/null 2>&1 || die "1Password CLI (op) não encontrado"
command -v security >/dev/null 2>&1 || die "este script usa o Chaveiro do macOS (security)"

slug="$(printf '%s' "$vault" | tr '[:upper:]' '[:lower:]' | sed -E 's/[^a-z0-9]+/-/g; s/^-+//; s/-+$//')"
[ -n "$slug" ] || die "nome de cofre inválido: $vault"

kc_account="cofre"
kc_service="op-service-account-$slug"
sa_name="cofre-$slug"
bin_dir="${COFRE_BIN_DIR:-$HOME/.local/bin}"
tpl_dir="${COFRE_CONFIG_DIR:-$HOME/.config/cofre}"
tpl="$tpl_dir/$slug.env.tpl"

# Cofre que não existe é criado; cofre com o mesmo nome é reaproveitado.
ensure_vault() {
  if op vault get "$vault" >/dev/null 2>&1; then
    echo "cofre: cofre \"$vault\" já existe; reaproveitando"
  else
    op vault create "$vault" --description "Segredos usados por agentes via Service Account $sa_name" >/dev/null
    echo "cofre: cofre \"$vault\" criado"
  fi
}

# Com a conta de serviço do cofre-setup, ela precisa enxergar o cofre; sem ela, cria uma conta só
# de leitura para o cofre, uma vez, com o token direto no Chaveiro.
ensure_service_account() {
  if global="$(security find-generic-password -a "$kc_account" -s "op-service-account" -w 2>/dev/null)"; then
    OP_SERVICE_ACCOUNT_TOKEN="$global" op vault get "$vault" >/dev/null 2>&1 \
      || die "a conta de serviço do cofre não enxerga \"$vault\": rode cofre-setup --add \"$vault\""
    unset global
    echo "cofre: a conta de serviço do cofre-setup já enxerga \"$vault\""
  elif security find-generic-password -a "$kc_account" -s "$kc_service" >/dev/null 2>&1; then
    echo "cofre: Service Account do cofre já está no Chaveiro"
  else
    token="$(op service-account create "$sa_name" --vault "$vault:read_items" --raw)" \
      || die "não consegui criar a Service Account $sa_name (o plano do 1Password tem Service Accounts?)"
    security add-generic-password -a "$kc_account" -s "$kc_service" \
      -l "1Password Service Account $sa_name" -U -w "$token"
    unset token
    echo "cofre: Service Account \"$sa_name\" criada (só leitura em \"$vault\") e token salvo no Chaveiro"
  fi
}

# Service Account de leitura e escrita no cofre (cofre.sh <cofre> --escrita). Com ela, o cofre-put
# e o cofre-sync gravam direto no 1Password, sem a digital. O token dela substitui o do Chaveiro; a
# conta antiga, só de leitura, continua existindo até ser apagada no app (a CLI não apaga contas de
# serviço). O arquivo <slug>.escrita marca que o token do Chaveiro pode gravar.
ensure_write_service_account() {
  marker="$tpl_dir/$slug.escrita"
  if [ -f "$marker" ]; then
    echo "cofre: a Service Account do cofre já grava; nada a fazer"
    return
  fi
  token="$(op service-account create "$sa_name-escrita" --vault "$vault:read_items,write_items" --raw)" \
    || die "não consegui criar a Service Account $sa_name-escrita (a digital foi aceita?)"
  # O token entra no Chaveiro pelo stdin do `security -i`, nunca por argumento de processo.
  quoted="$(printf '%s' "$token" | sed 's/\\/\\\\/g; s/"/\\"/g')"
  printf 'add-generic-password -U -a "%s" -s "%s" -l "1Password Service Account %s-escrita" -w "%s"\n' \
    "$kc_account" "$kc_service" "$sa_name" "$quoted" | security -i >/dev/null 2>&1 \
    || die "não consegui gravar o token no Chaveiro"
  unset token quoted
  mkdir -p "$tpl_dir"
  : >"$marker"
  echo "cofre: Service Account \"$sa_name-escrita\" criada (leitura e escrita em \"$vault\"); token trocado no Chaveiro"
  echo "cofre: apague no 1Password (Desenvolvedor > Contas de serviço) a conta antiga \"$sa_name\", só de leitura"
}
