#!/bin/sh
# Blocks private files and real company or job names from being committed or pushed.
#   check-private.sh staged          what is about to be committed
#   check-private.sh commits <sha>.. each listed commit (used before a push)
# Real names are read from this PC at run time and are never stored in the repository.
export LC_ALL=C.UTF-8
# Where they are read from is this PC's own setting, never published:
#   git config tracker.jobsDir  a folder holding one folder per company and job
#   git config tracker.db       an older tracker's db.json, if there is one
home=$(cygpath -u "$USERPROFILE" 2>/dev/null || echo "$HOME")
jobs_dir=${TRACKER_JOBS_DIR:-$(git config --get tracker.jobsDir || echo "$home/Documents/Applications/Job")}
dbs=${TRACKER_DB:-$(git config --get tracker.db)}

tmp=$(mktemp -d) || exit 1
trap 'rm -rf "$tmp"' EXIT

{
  [ -d "$jobs_dir" ] && find "$jobs_dir" -mindepth 1 -maxdepth 3 -type d |
    sed 's|.*/||; s/^\[[^]]*\] *//'
  [ -f "$dbs" ] && grep -oE '"(company|job_name)": *"[^"]+"' "$dbs" |
    sed 's/^"[a-z_]*": *"//; s/"$//'
} | awk 'length($0) >= 3 && tolower($0) !~ /^(new folder|neuer ordner)/' | sort -u > "$tmp/names"

if [ ! -s "$tmp/names" ]; then
  echo "check-private: no list of real names found, so nothing can be verified." >&2
  exit 1
fi

failed=0
# $1 = path, $2 = git object holding its content
check() {
  case $(printf '%s' "$1" | tr 'A-Z' 'a-z') in
    src-tauri/icons/*) ;;
    # The README's screenshots, taken with made-up data only.
    assets/screenshots/*.png) ;;
    data/*|*/data/*|*db.json|*.pdf|*.doc|*.docx|*.csv|*.db|*.sqlite*|*.zip|*.env*|*.key|*.pem|*.png|*.jpg|*.jpeg)
      echo "check-private: private file type: $1" >&2; failed=1; return ;;
  esac
  hit=$( { printf '%s\n' "$1"; git cat-file -p "$2"; } | grep -a -o -i -w -F -f "$tmp/names" | sort -u)
  if [ -n "$hit" ]; then
    echo "check-private: real name in $1: $hit" >&2; failed=1
  fi
}

if [ "$1" = staged ]; then
  git -c core.quotepath=off diff --cached --name-only --diff-filter=ACMR > "$tmp/files"
  while IFS= read -r f; do check "$f" ":$f"; done < "$tmp/files"
else
  shift
  for c in "$@"; do
    if git log -1 --format=%B "$c" | grep -q -i -w -F -f "$tmp/names"; then
      echo "check-private: real name in the message of commit $c" >&2; failed=1
    fi
    git -c core.quotepath=off diff-tree --root --no-commit-id -r --name-only --diff-filter=ACMR "$c" > "$tmp/files"
    while IFS= read -r f; do check "$f" "$c:$f"; done < "$tmp/files"
  done
fi
exit $failed
