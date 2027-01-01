"""Forward existing macOS shell functions to the Rust terminal command."""
import os
import sys
from pathlib import Path

if sys.argv[1:2] != ["terminal"]:
    raise SystemExit("Use AgyDesk terminal [args]")
binary = Path(__file__).resolve().parents[1] / "MacOS" / "AgyDesk"
os.execv(binary, [str(binary), *sys.argv[1:]])
