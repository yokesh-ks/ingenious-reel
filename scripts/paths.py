"""Stable path anchors for all ghost-editor scripts.

Import after adding scripts/ to sys.path:
    from paths import LIBRARY_DIR, SCRIPTS_DIR, SKILL_DIR, PROJECT_DIR

LIBRARY_DIR respects the IR_LIBRARY_DIR env override so a workspace can
redirect assets without touching the skill.
"""
import os

_SCRIPTS    = os.path.dirname(os.path.abspath(__file__))             # project_root/scripts/
PROJECT_DIR = os.path.dirname(_SCRIPTS)                              # project root
SKILL_DIR   = os.path.join(PROJECT_DIR, ".agents", "skills", "ghost-editor")

SCRIPTS_DIR = _SCRIPTS
LIBRARY_DIR = os.environ.get("IR_LIBRARY_DIR") or os.path.join(PROJECT_DIR, "library")
