#!/bin/bash
# cmp.sh MODEL...: compare.py with a fingerprint that is no white label and no other script's
# TUYA_DEFS names the dump (default ./tuya_defs.json, resolved before changing to the repository);
# COMPARE_DIR compares scripts of another directory (a TUYA_OUT dry run) instead of devices/.
DEFS=$(realpath "${TUYA_DEFS:-tuya_defs.json}"); DIR=()
if [ -n "$COMPARE_DIR" ]; then DIR=(--dir "$(realpath "$COMPARE_DIR")"); fi
cd "$(dirname "$0")/../../../../.."
for m in "$@"; do
  # the device: a fingerprint (modelID, manufacturerName, softwareBuildID) whose manufacturer is
  # no white label's and no other script's, else the first zigbee model
  IFS=$'\t' read -r mid man sw < <(python3 -c "
import json,glob,re
d={x['model']:x for x in json.load(open('$DEFS'))}['$m']
wl={f.get('manufacturerName') for w in d['white_label'] for f in (w.get('fingerprint') or [])}
other=set()
for f in glob.glob('devices/*/*.rhai'):
  src=open(f).read()
  if '/tuya/' in f or re.search(r'^    model: \"' + re.escape(d['model']) + r'\",', src, re.M): continue
  other|=set(re.findall(r'manufacturer_name: \"([^\"]+)\"', src))
own=[f for f in d['fingerprint'] if f.get('modelID') and not f.get('endpoints') and f.get('manufacturerName') not in wl]
# a manufacturer other scripts also name (with other modelIDs) is still fine as a last resort
c=[f for f in own if f.get('manufacturerName') not in other] or own
# tab separated: models and manufacturers may contain spaces
if c: print(c[0]['modelID'], c[0].get('manufacturerName') or '-', c[0].get('softwareBuildID') or '-', sep='\t')
elif d['zigbee_model']: print(d['zigbee_model'][0], '-', '-', sep='\t')
else:
  # fingerprints with endpoints only: compare.py finds the script by its model
  ep=[f for f in d['fingerprint'] if f.get('modelID') and f.get('manufacturerName') not in wl]
  if ep: print(ep[0]['modelID'], ep[0].get('manufacturerName') or '-', ep[0].get('softwareBuildID') or '-', sep='\t')
  else: print('NONE', 'NONE', 'NONE', sep='\t')")
  if [ "$mid" = NONE ]; then echo "$m: WL-ONLY"; continue; fi
  args=(--model-id "$mid")
  [ "$man" != "-" ] && args+=(--manufacturer "$man")
  [ "$sw" != "-" ] && args+=(--sw-build-id "$sw")
  r=$(python3 .claude/skills/migrate-converter/scripts/compare.py "$m" "${args[@]}" "${DIR[@]}" 2>&1 | tail -8)
  # exposes functions: every device the definition matches and the dummy device (exposes_fn.py)
  if echo "$r" | grep -q "^identical"; then
    while IFS=$'\t' read -r -a v; do
      [ ${#v[@]} -eq 0 ] && continue
      r=$(python3 .claude/skills/migrate-converter/scripts/compare.py "$m" "${v[@]}" --exposes-only "${DIR[@]}" 2>&1 | tail -8)
      echo "$r" | grep -q "^identical" || { r="variant ${v[*]}:"$'\n'"$r"; break; }
    done < <(TUYA_DEFS="$DEFS" python3 .claude/skills/migrate-converter/scripts/tuya/exposes_fn.py samples "$m")
  fi
  if echo "$r" | grep -q "^identical"; then echo "$m: identical"; else echo "== $m"; echo "$r"; fi
done
