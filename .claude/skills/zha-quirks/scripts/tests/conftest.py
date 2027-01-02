import json
import os
import sys
from pathlib import Path

import pytest

FIXTURES = Path(__file__).parent / "fixtures"
sys.path.insert(0, str(Path(__file__).parents[1]))
# the registry of four quirks (dump_registry.py's output for them), not the cached full one
os.environ["ZHA_REGISTRY"] = str(FIXTURES / "registry.json")


@pytest.fixture
def herdsman_defs():
    return {d["model"]: d for d in json.loads((FIXTURES / "herdsman.json").read_text())}


@pytest.fixture
def zcl():
    return json.loads((FIXTURES / "zcl.json").read_text())
