#!/bin/sh
# Deixa o git assinar commits com uma chave SSH de um cofre, sem digital do 1Password.
#
# Uso: cofre-ssh-setup.sh <cofre> [título da chave]   (o cofre.sh chama com --ssh-sign)
#
# - A chave mora no cofre como item "SSH Key". O CLI do 1Password não importa uma
#   chave existente: sem item com esse título, uma ed25519 nova é gerada no cofre.
#   Para usar uma chave que já existe, mova o item para o cofre pelo app e rode de novo.
# - A Service Account só de leitura do cofre (token no Chaveiro) entrega a chave ao
#   cofre-ssh-sign, que o git usa como gpg.ssh.program.
# - Antes de mexer no gitconfig, uma assinatura de teste é feita e conferida.
set -eu

[ $# -ge 1 ] || { echo "cofre: uso: cofre-ssh-setup.sh <cofre> [título]" >&2; exit 2; }
vault="$1"
title="${2:-}"
script_dir="$(cd "$(dirname "$0")" && pwd)"
. "$script_dir/cofre-lib.sh"

for tool in ssh-keygen ssh-agent ssh-add git python3; do
  command -v "$tool" >/dev/null 2>&1 || die "$tool não encontrado"
done
[ -n "$title" ] || title="Git Signing"
title="$(printf '%s' "$title" | sed -E 's/[^A-Za-z0-9 ._-]+/-/g')"

# 1. Cofre e chave
ensure_vault
if op item get "$title" --vault "$vault" >/dev/null 2>&1; then
  echo "cofre: chave \"$title\" já está no cofre; reaproveitando"
else
  op item create --vault "$vault" --category "SSH Key" --title "$title" \
    --ssh-generate-key ed25519 >/dev/null
  echo "cofre: chave SSH ed25519 \"$title\" gerada no cofre"
fi
# Do JSON do item saem só o id e a categoria; nada mais é impresso.
meta="$(op item get "$title" --vault "$vault" --format json \
  | python3 -c 'import json,sys; i=json.load(sys.stdin); print(i["id"], i.get("category", ""))')"
item_id="${meta%% *}"
[ "${meta#* }" = "SSH_KEY" ] || die "o item \"$title\" do cofre não é uma chave SSH"
public_key="$(op read "op://$vault/$item_id/public key")"
case "$public_key" in
  ssh-*) ;;
  *) die "não consegui ler a chave pública de \"$title\"" ;;
esac

# 2. Service Account só de leitura
ensure_service_account

# 3. Assinador e configuração dele (só referências e a chave pública)
mkdir -p "$tpl_dir" "$bin_dir"
conf="$tpl_dir/ssh-sign.conf"
# O cofre entra pelo id, para a referência sobreviver a uma troca de nome do cofre.
vault_id="$(op vault get "$vault" --format json | python3 -c 'import json,sys; print(json.load(sys.stdin)["id"])')"
printf 'slug=%s\nref=op://%s/%s/private key\n' "$slug" "$vault_id" "$item_id" > "$conf"
chmod 600 "$conf"
pub="$tpl_dir/ssh-sign.pub"
printf '%s\n' "$public_key" > "$pub"
chmod 644 "$pub"
install -m 0755 "$script_dir/cofre-ssh-sign" "$bin_dir/cofre-ssh-sign"

# 4. Prova: assina pela Service Account e confere com a chave pública.
probe="$(mktemp -d)"
trap 'rm -rf "$probe"' EXIT
printf 'cofre\n' > "$probe/buf"
"$bin_dir/cofre-ssh-sign" -Y sign -n git -f "$pub" -U "$probe/buf" >/dev/null 2>&1 \
  || die "a assinatura de teste pela Service Account falhou"
printf 'cofre %s\n' "$public_key" > "$probe/allowed"
ssh-keygen -Y verify -f "$probe/allowed" -I cofre -n git -s "$probe/buf.sig" < "$probe/buf" >/dev/null 2>&1 \
  || die "a assinatura de teste não confere com a chave pública"
echo "cofre: assinatura de teste conferida, sem digital"

# 5. Git
for key in gpg.format gpg.ssh.program user.signingkey; do
  echo "cofre: antes, $key=$(git config --global --get "$key" || echo '(vazio)')"
done
git config --global gpg.format ssh
git config --global gpg.ssh.program "$bin_dir/cofre-ssh-sign"
git config --global user.signingkey "$public_key"

echo "cofre: pronto"
echo "  chave:      $title (op://$vault/$item_id)"
echo "  pública:    $public_key"
echo "  assinador:  $bin_dir/cofre-ssh-sign (gpg.ssh.program do git)"
echo "  commit.gpgsign: $(git config --global --get commit.gpgsign || echo '(vazio; ligue com git config --global commit.gpgsign true)')"
echo "  GitHub:     gh ssh-key add \"$pub\" --type signing --title \"$title\""
