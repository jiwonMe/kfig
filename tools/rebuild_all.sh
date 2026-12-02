#!/bin/bash
# re-render every hand port and rebuild the comparison sheets
cd "$(dirname "$0")/.."
for f in specs/*.kfig; do id=$(basename $f .kfig); bin/kfig render $f -o renders/$id >/dev/null 2>&1 && echo "ok $id" || echo "FAIL $id"; done
python3 tools/sheets.py
