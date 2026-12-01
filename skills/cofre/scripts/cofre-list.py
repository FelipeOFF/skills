#!/usr/bin/env python3
"""Lista os segredos de um cofre e regera o template do cofre-run com todos eles.

Uso: cofre-list.py <cofre>

Usa a Service Account do cofre (token no Chaveiro), então não pede senha.
Lê só nomes, origens e rótulos de campo. Nenhum valor é impresso nem gravado:
o template guarda apenas referências op://<cofre>/<id do item>/<campo>.
"""
import json
import os
import re
import subprocess
import sys

PREFERRED_FIELDS = ("credential", "password", "api key", "token", "secret")


def die(msg):
    print(f"cofre: {msg}", file=sys.stderr)
    sys.exit(2)


def slugify(name):
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")


def env_from(text):
    return re.sub(r"[^A-Z0-9]+", "_", text.upper()).strip("_") or "SECRET"


def sa_env(slug):
    # A conta de serviço do cofre-setup vale para todos os cofres dela; sem ela, a do cofre.
    token = ""
    for service in ("op-service-account", f"op-service-account-{slug}"):
        found = subprocess.run(
            ["security", "find-generic-password", "-a", "cofre", "-s", service, "-w"],
            capture_output=True, text=True,
        )
        if found.returncode == 0 and found.stdout.strip():
            token = found.stdout.strip()
            break
    if not token:
        die("nenhuma Service Account no Chaveiro; rode /cofre setup")
    env = dict(os.environ)
    env["OP_SERVICE_ACCOUNT_TOKEN"] = token
    return env


def op_json(args, env):
    out = subprocess.run(["op", *args, "--format", "json"], check=True, capture_output=True, text=True, env=env)
    return json.loads(out.stdout)


def pick_field(fields):
    secret = [f for f in fields if f.get("type") == "CONCEALED" and f.get("label")]
    for wanted in PREFERRED_FIELDS:
        for f in secret:
            if f["label"].lower() == wanted:
                return f["label"]
    return secret[0]["label"] if secret else None


def describe(item, env, vault):
    full = op_json(["item", "get", item["id"], "--vault", vault], env)
    fields = full.get("fields", [])
    note = next((f.get("value") or "" for f in fields if f.get("purpose") == "NOTES"), "")
    field = pick_field(fields)
    match = re.match(r"Copiado de (op://\S.*)$", note.strip())
    origin = match.group(1) if match else ""
    env_name = env_from(origin.rstrip("/").rsplit("/", 1)[-1]) if origin else env_from(item["title"])
    del fields, full
    return env_name, field, origin


def main():
    if len(sys.argv) != 2:
        die("uso: cofre-list.py <cofre>")
    vault = sys.argv[1]
    slug = slugify(vault) or die(f"nome de cofre inválido: {vault}")
    env = sa_env(slug)
    try:
        items = op_json(["item", "list", "--vault", vault], env)
    except subprocess.CalledProcessError:
        die(f'não consegui listar o cofre "{vault}" com a Service Account')

    rows, seen = [], set()
    for item in sorted(items, key=lambda i: i["title"].lower()):
        env_name, field, origin = describe(item, env, vault)
        if not field:
            rows.append((None, item["title"], "sem campo secreto; ignorado"))
            continue
        base, n = env_name, 2
        while env_name in seen:
            env_name, n = f"{base}_{n}", n + 1
        seen.add(env_name)
        rows.append((f'{env_name}="op://{vault}/{item["id"]}/{field}"', item["title"], origin or "item criado à mão"))

    tpl_dir = os.environ.get("COFRE_CONFIG_DIR", os.path.expanduser("~/.config/cofre"))
    os.makedirs(tpl_dir, exist_ok=True)
    tpl = os.path.join(tpl_dir, f"{slug}.env.tpl")
    lines = [r[0] for r in rows if r[0]]
    with open(tpl, "w") as fh:
        fh.write("\n".join(lines) + ("\n" if lines else ""))
    os.chmod(tpl, 0o600)

    print(f'cofre: "{vault}" tem {len(items)} item(ns); {len(lines)} variável(is) no template')
    for line, title, origin in rows:
        name = line.split("=", 1)[0] if line else "-"
        print(f"  {name:<28} {title:<40} {origin}")
    print(f"  template: {tpl}")
    print(f'  uso:      cofre-run "{vault}" -- <comando>')


if __name__ == "__main__":
    main()
