"""Une partie du banc sur un moteur, dans son propre processus."""
import traceback

import listed_cases
import other_changes

PARTS = (*listed_cases.GROUPS, *other_changes.GROUPS)


def play(engine, part, pattern, keep, results):
    try:
        if part in listed_cases.GROUPS:
            projects = listed_cases.play(engine, part, pattern, keep)
        else:
            projects = other_changes.play(engine, part, keep)
        lines = [(p.name, p.checks, len(p.failures)) for p in projects]
    except Exception:
        traceback.print_exc()
        lines = [(f"{part} (arrêté par une erreur du banc)", 0, 1)]
    results.put((engine, part, lines))
