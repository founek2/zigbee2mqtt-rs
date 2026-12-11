"""Where things are: the repository, the JavaScript helpers, and the names of brand folders and
script files under devices/ (SKILL.md, step 3)."""

import os
import re
import unicodedata
from pathlib import Path

PACKAGE = Path(__file__).resolve().parent
SCRIPTS = PACKAGE.parent
JS = SCRIPTS / "js"
ROOT = SCRIPTS.parents[3]
DEVICES = ROOT / "devices"

# vendors spelled differently in herdsman than our brand folder
ALIASES = {"aurora": "aurora_lighting", "robb_smarrt": "robb", "third_reality_inc": "third_reality"}


def brand_folder(vendor: str, devices: Path = DEVICES) -> str:
    """devices/<brand>: accents dropped (`Nobé` -> `nobe`), runs of other characters one `_`,
    none at the edges (`SMaBiT (Bitron Video)` -> `smabit_bitron_video`), herdsman's other
    spellings of a brand (ALIASES) in its folder; an existing folder spelled the older way
    (`Sinopé` -> `sinop`) is kept."""
    plain = unicodedata.normalize("NFKD", vendor).encode("ascii", "ignore").decode().lower()
    name = re.sub(r"[^a-z0-9]+", "_", plain).strip("_")
    name = ALIASES.get(name, name)
    legacy = re.sub(r"[^a-z0-9]", "_", vendor.lower()).strip("_")
    if not (devices / name).is_dir() and (devices / legacy).is_dir():
        return legacy
    return name


def script_name(model: str) -> str:
    """The script file of a model: lower case, other characters than letters and digits `_`."""
    return re.sub(r"[^a-z0-9]", "_", model.lower()) + ".rhai"


def node_path() -> Path:
    """NODE_PATH of hc-setup.sh (herdsman-converters and zigbee-herdsman)."""
    value = os.environ.get("NODE_PATH")
    if not value:
        raise SystemExit('NODE_PATH is not set: export NODE_PATH="$(scripts/hc-setup.sh)"')
    return Path(value)
