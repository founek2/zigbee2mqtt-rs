import os
import sys
from pathlib import Path

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

needs_node = pytest.mark.skipif(not os.environ.get("NODE_PATH"), reason="needs NODE_PATH (scripts/hc-setup.sh)")
