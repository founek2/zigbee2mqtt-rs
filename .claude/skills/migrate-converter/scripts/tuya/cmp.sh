#!/bin/bash
# cmp.sh MODEL...: compare.py with a fingerprint that is no white label and no other script's
# TUYA_DEFS names the dump (default ./tuya_defs.json, resolved before changing to the repository);
# COMPARE_DIR compares scripts of another directory (a TUYA_OUT dry run) instead of devices/.
DEFS=$(realpath "${TUYA_DEFS:-tuya_defs.json}"); DIR=()
if [ -n "$COMPARE_DIR" ]; then DIR=(--dir "$(realpath "$COMPARE_DIR")"); fi
cd "$(dirname "$0")/../../../../.."
for m in "$@"; do
  read mid man < <(python3 -c "
import json,glob,re
d={x['model']:x for x in json.load(open('$DEFS'))}['$m']
wl={f.get('manufacturerName') for w in d['white_label'] for f in (w.get('fingerprint') or [])}
other=set()
for f in glob.glob('devices/*/*.rhai'):
  if '/tuya/' in f: continue
  other|=set(re.findall(r'manufacturer_name: \"([^\"]+)\"', open(f).read()))
c=[f for f in d['fingerprint'] if f.get('manufacturerName') not in wl|other]
if c: print(c[0]['modelID'], c[0]['manufacturerName'])
elif d['zigbee_model']: print(d['zigbee_model'][0], '-')
else: print('NONE NONE')")
  if [ "$mid" = NONE ]; then echo "$m: WL-ONLY"; continue; fi
  if [ "$man" = "-" ]; then r=$(python3 .claude/skills/migrate-converter/scripts/compare.py "$m" --model-id "$mid" "${DIR[@]}" 2>&1 | tail -8)
  else r=$(python3 .claude/skills/migrate-converter/scripts/compare.py "$m" --model-id "$mid" --manufacturer "$man" "${DIR[@]}" 2>&1 | tail -8); fi
  if echo "$r" | grep -q "^identical"; then echo "$m: identical"; else echo "== $m"; echo "$r"; fi
done
