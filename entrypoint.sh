#!/bin/sh
# GitHub passes action inputs to Docker actions as INPUT_<NAME> variables.
set -eu

export REPOBEATS_TOKEN="${INPUT_TOKEN:-}"
export REPOBEATS_USER="${INPUT_USER:-}"
export REPOBEATS_REPO="${INPUT_REPO:-}"
export REPOBEATS_CARD="${INPUT_CARD:-}"
export REPOBEATS_THEME="${INPUT_THEME:-}"
export REPOBEATS_SIZE="${INPUT_SIZE:-}"
export REPOBEATS_PERIOD="${INPUT_PERIOD:-}"
export REPOBEATS_COLORS="${INPUT_COLORS:-}"
export REPOBEATS_ANIMATE="${INPUT_ANIMATE:-}"
export REPOBEATS_GRAPH_OPTIONS="${INPUT_GRAPH_OPTIONS:-}"
export REPOBEATS_LANGUAGES_OPTIONS="${INPUT_LANGUAGES_OPTIONS:-}"
export REPOBEATS_STREAK_OPTIONS="${INPUT_STREAK_OPTIONS:-}"
export REPOBEATS_STATS_OPTIONS="${INPUT_STATS_OPTIONS:-}"
export REPOBEATS_PIN_OPTIONS="${INPUT_PIN_OPTIONS:-}"
export REPOBEATS_STYLE_OPTIONS="${INPUT_STYLE_OPTIONS:-}"
export REPOBEATS_METRICS_ACHIEVEMENTS_OPTIONS="${INPUT_METRICS_ACHIEVEMENTS_OPTIONS:-}"
export REPOBEATS_METRICS_ACTIVITY_OPTIONS="${INPUT_METRICS_ACTIVITY_OPTIONS:-}"
export REPOBEATS_METRICS_CALENDAR_OPTIONS="${INPUT_METRICS_CALENDAR_OPTIONS:-}"
export REPOBEATS_METRICS_CODE_OPTIONS="${INPUT_METRICS_CODE_OPTIONS:-}"
export REPOBEATS_GIST_ID="${INPUT_GIST_ID:-}"
export REPOBEATS_GIST_OPTIONS="${INPUT_GIST_OPTIONS:-}"
export REPOBEATS_TROPHY_OPTIONS="${INPUT_TROPHY_OPTIONS:-}"
export REPOBEATS_HERO_OPTIONS="${INPUT_HERO_OPTIONS:-}"
export REPOBEATS_HERO_IMAGE="${INPUT_HERO_IMAGE:-}"
export REPOBEATS_ARCADE_OPTIONS="${INPUT_ARCADE_OPTIONS:-}"
export REPOBEATS_CHAT_OPTIONS="${INPUT_CHAT_OPTIONS:-}"
export REPOBEATS_CHAT_MESSAGES="${INPUT_CHAT_MESSAGES:-}"
export REPOBEATS_CHAT_FILE="${INPUT_CHAT_FILE:-}"
export REPOBEATS_FILENAME="${INPUT_FILENAME:-}"
export REPOBEATS_MAX_PAGES="${INPUT_MAX_PAGES:-}"

cd "${GITHUB_WORKSPACE:-.}"
repobeats

if [ "${INPUT_OUTPUT_ACTION:-none}" = "commit" ]; then
  file="${INPUT_FILENAME:-repobeats.svg}"
  git config --global --add safe.directory "$PWD"
  if git status --porcelain -- "$file" | grep -q .; then
    git config user.name "github-actions[bot]"
    git config user.email "41898282+github-actions[bot]@users.noreply.github.com"
    git add -- "$file"
    git commit -m "${INPUT_COMMIT_MESSAGE:-chore: update repobeats card}"
    git push origin HEAD
  else
    echo "Card unchanged, nothing to commit."
  fi
fi
