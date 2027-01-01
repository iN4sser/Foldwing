#!/bin/bash
# Fails if anything that looks like a key or a password is in the files or their history.
# Shows only where it is, never what it is.
cd "$(dirname "$0")/.." || exit 1
looks='-----BEGIN [A-Z ]*PRIVATE KEY|untrusted comment: .*secret key|dW50cnVzdGVkIGNvbW1lbnQ6IHJzaWdu|GOCSPX-[A-Za-z0-9_-]{10}|AIza[0-9A-Za-z_-]{30}|AKIA[0-9A-Z]{16}|gh[pousr]_[A-Za-z0-9]{30}|github_pat_[A-Za-z0-9_]{30}|xox[abpr]-[0-9A-Za-z-]{10}|sk-[A-Za-z0-9_-]{24}|ya29\.[A-Za-z0-9_-]{20}|[A-Za-z0-9_~.-]{3}8Q~[A-Za-z0-9_~.-]{30}|client_secret["'"'"']? *[:=] *["'"'"'][^"'"'"']{6}|(secrets|env)\.[A-Z_]*(SIGNING|PASSWORD|PRIVATE)'
found=0
while read -r c; do
  f=$(git grep -lIE -e "$looks" "$c" -- . ':!.github/no-secrets.sh') && { echo "$f"; found=1; }
done < <(git rev-list --all)
git log --all --name-only --format= | sort -u | grep -iE '\.(key|pem|p12|pfx|keystore|jks|kdbx)$|(^|/)\.env|id_rsa|id_ed25519' && found=1
[ $found = 0 ] && echo "No keys or passwords in $(git rev-list --all --count) commits."
exit $found
