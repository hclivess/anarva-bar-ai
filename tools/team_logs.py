"""The whole of a run's logs as one text, for the tools that look at allied teams together (`lab_close`, `help_close`,
`share_close`).

A real game writes every team's lines into `infolog.txt`. A practice game in memory writes team 0's there and each other
team's into its own `infolog_t<N>.txt`: read alone, the first told "constructors asked of an ally's lab: 0" of a game in
which team 3 asked for seven (sim lab1_ac).
"""
import pathlib


def read(run):
    """Every team's log of the run (its folder, or its `g00`), one after the other: each line names its team (`@t3`)"""
    p = pathlib.Path(run)
    p = p if (p / "infolog.txt").exists() else p / "g00"
    logs = [p / "infolog.txt", *sorted(p.glob("infolog_t*.txt"))]
    return "\n".join(x.read_text(encoding="utf8", errors="replace") for x in logs)
