#!/bin/bash
# Asks Google whether GOOGLE_CLIENT_SECRET belongs to Foldwing's registration. Shows only Google's answer, never the secret.
# A made-up sign-in code is sent along: with the right secret Google complains about the code, otherwise about the secret.
cd "$(dirname "$0")/.." || exit 1
if [ -z "$GOOGLE_CLIENT_SECRET" ]; then
  echo "No secret is set, so the app will have no Google sign-in."
  exit 0
fi
case "$GOOGLE_CLIENT_SECRET" in
  GOCSPX-*[[:space:]]*) echo "It has a space or a line break inside or at its end." ;;
  GOCSPX-*) echo "It looks like a Google client secret." ;;
  *) echo "It does not look like a Google client secret, which starts with GOCSPX-." ;;
esac
id=$(sed -n 's/^const GOOGLE: &str = "\(.*\)";$/\1/p' crates/engine/src/signin.rs)
answer=$(printf %s "$GOOGLE_CLIENT_SECRET" | tr -d '[:space:]' | curl -sS https://oauth2.googleapis.com/token -d "client_id=$id" --data-urlencode client_secret@- \
  -d grant_type=authorization_code -d code=4/0made-up -d redirect_uri=http://127.0.0.1:1 -d code_verifier=made-up-made-up-made-up-made-up-made-up-made-up)
error=$(jq -r '.error // "none"' <<< "$answer")
echo "Google says: $error, $(jq -r '.error_description // ""' <<< "$answer")"
[ "$error" = invalid_grant ] && echo "The secret is right." && exit 0
echo "::error::Google does not accept the secret. See docs/sign-in.md"
exit 1
