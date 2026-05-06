#!/usr/bin/env bash
#
# scripts/check-anchors.bash — verify every {{#include}} resolves and
# every named anchor exists. Run from hylic-docs root.
#
# A missing referenced file or anchor is a non-zero exit; mdbook would
# silently render the directive as raw text otherwise.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

errs=0
while IFS= read -r line; do
    mdfile="${line%%:*}"
    rest="${line#*:}"
    rest="${rest#*:}"   # strip line number
    include="${rest##*\{\{#include }"
    include="${include%%\}\}*}"
    ref="${include%%:*}"
    anchor=""
    if [[ "$include" == *":"* ]]; then
        anchor="${include#*:}"
        # If the suffix is a digit (line range), there's no named anchor.
        [[ "$anchor" =~ ^[0-9] ]] && anchor=""
    fi
    mddir="$(dirname "$mdfile")"
    resolved="$(cd "$mddir" && realpath -m "$ref" 2>/dev/null || true)"
    if [ ! -f "$resolved" ]; then
        echo "ERROR [$mdfile]: file not found: $ref" >&2
        errs=$((errs + 1))
    elif [ -n "$anchor" ] && ! grep -q "ANCHOR: $anchor" "$resolved"; then
        echo "ERROR [$mdfile]: anchor \"$anchor\" not found in $resolved" >&2
        errs=$((errs + 1))
    fi
done < <(grep -rn "{{#include" book/src/ --include='*.md')

if [ "$errs" -gt 0 ]; then
    echo "$errs anchor/include error(s)" >&2
    exit 1
fi
echo "All {{#include}} directives resolve."
