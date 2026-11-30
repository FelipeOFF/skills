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

# Service Account só de leitura, criada uma vez; o token vai direto ao Chaveiro.
ensure_service_account() {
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
}
