"""Stable path anchors for all ghost-editor scripts.

Import after adding scripts/ to sys.path:
    from paths import LIBRARY_DIR, SCRIPTS_DIR, SKILL_DIR, PROJECT_DIR

LIBRARY_DIR respects the IR_LIBRARY_DIR env override so a workspace can
redirect assets without touching the skill.
"""
import os

_SCRIPTS = os.path.dirname(os.path.abspath(__file__))   # scripts/
_SKILL   = os.path.dirname(_SCRIPTS)                     # ghost-editor/
_SKILLS  = os.path.dirname(_SKILL)                       # skills/
_AGENTS  = os.path.dirname(_SKILLS)                      # .agents/
PROJECT_DIR = os.path.dirname(_AGENTS)                   # project root

SCRIPTS_DIR  = _SCRIPTS
SKILL_DIR    = _SKILL
LIBRARY_DIR  = os.environ.get("IR_LIBRARY_DIR") or os.path.join(PROJECT_DIR, "library")
