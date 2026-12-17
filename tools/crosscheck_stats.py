#!/usr/bin/env python3
"""M4-8 -- independent cross-check of Graphite's Hero stats.

Recomputes the Hero's preflop/postflop stat flags straight from the raw
Winamax hand history files, with its own parser and its own implementation
of the PRD section 10.2 definitions (it never reads the Rust code or the
stat columns' logic), then compares them, hand by hand, with the flags
Graphite stored in `hand_players` for the same hands.

Read-only: the database is opened with `mode=ro`. Prints aggregate numbers
only by default; `--examples N` also prints up to N disagreeing HandIds per
stat (identifiers only, never hand content -- R-PRIVACY).

Usage:
    python tools/crosscheck_stats.py --db %LOCALAPPDATA%/Graphite/graphite.db \
        --history "%APPDATA%/winamax/documents/accounts/<PSEUDO>/history"
"""

from __future__ import annotations

import argparse
import glob
import os
import re
import sqlite3
import sys
from dataclasses import dataclass, field

HAND_ID_RE = re.compile(r"HandId: (#\S+) ")
BUTTON_RE = re.compile(r"Seat #(\d+) is the button")
SEAT_RE = re.compile(r"^Seat (\d+): (.+) \(\d+")
VERBS = ("folds", "checks", "calls", "raises", "bets")
STEAL_POSITIONS = {"CO", "BTN", "SB"}

# (code, Graphite opportunity column or None if it equals another stat's, Graphite action column)
STATS = [
    ("VPIP", "vpip_opp", "vpip"),
    ("PFR", "vpip_opp", "pfr"),
    ("RFI", "rfi_opp", "rfi"),
    ("3B", "tb_opp", "tb"),
    ("F3B", "f3b_opp", "f3b"),
    ("ATS", "ats_opp", "ats"),
    ("FSTEAL", "fsteal_opp", "fsteal"),
    ("RSTEAL", "fsteal_opp", "rsteal"),
    ("CBF", "cbf_opp", "cbf"),
    ("FCBF", "fcbf_opp", "fcbf"),
    ("WTSD", "saw_flop", "went_sd"),
    ("WSD", "went_sd", "won_sd"),
]


@dataclass
class Step:
    pseudo: str
    verb: str
    raises_before: int
    entrants_before: frozenset[str]
    folds_only_before: bool


@dataclass
class Hand:
    hand_id: str
    hero: str | None = None
    button: int | None = None
    seats: dict[int, str] = field(default_factory=dict)
    dealt: set[str] = field(default_factory=set)
    actions: dict[str, list[tuple[str, str]]] = field(default_factory=dict)  # street -> [(pseudo, verb)]
    collected: set[str] = field(default_factory=set)
    small_blind: str | None = None
    big_blind: str | None = None
    has_flop: bool = False
    has_showdown: bool = False


def split_actor(line: str, pseudos: list[str]) -> tuple[str, str] | None:
    """Longest seat pseudo that prefixes `line`, followed by a known verb."""
    for pseudo in pseudos:  # sorted longest first
        if line.startswith(pseudo + " "):
            rest = line[len(pseudo) + 1 :]
            return pseudo, rest
    return None


def parse_hand(block: str) -> Hand | None:
    lines = block.splitlines()
    if not lines:
        return None
    match = HAND_ID_RE.search(lines[0])
    if not match:
        return None
    hand = Hand(hand_id=match.group(1))
    if len(lines) > 1 and (button := BUTTON_RE.search(lines[1])):
        hand.button = int(button.group(1))

    street = "header"
    for line in lines[1:]:
        if line.startswith("*** "):
            if line.startswith("*** ANTE/BLINDS"):
                street = "blinds"
            elif line.startswith("*** PRE-FLOP"):
                street = "pre"
            elif line.startswith("*** FLOP"):
                street, hand.has_flop = "flop", True
            elif line.startswith("*** TURN"):
                street = "turn"
            elif line.startswith("*** RIVER"):
                street = "river"
            elif line.startswith("*** SHOW DOWN"):
                street, hand.has_showdown = "showdown", True
            elif line.startswith("*** SUMMARY"):
                street = "summary"
            continue
        if street == "header":
            if seat := SEAT_RE.match(line):
                hand.seats[int(seat.group(1))] = seat.group(2)
            continue
        if street == "summary":
            continue
        if line.startswith("Dealt to "):
            hand.hero = line[len("Dealt to ") :].rsplit(" [", 1)[0]
            continue
        pseudos = sorted(hand.seats.values(), key=len, reverse=True)
        actor = split_actor(line, pseudos)
        if actor is None:
            continue
        pseudo, rest = actor
        if rest.startswith("posts "):
            hand.dealt.add(pseudo)
            if rest.startswith("posts small blind") and hand.small_blind is None:
                hand.small_blind = pseudo
            elif rest.startswith("posts big blind") and hand.big_blind is None:
                hand.big_blind = pseudo
        elif rest.startswith("collected "):
            hand.collected.add(pseudo)
        else:
            verb = rest.split(" ", 1)[0]
            if verb in VERBS:
                hand.dealt.add(pseudo)
                hand.actions.setdefault(street, []).append((pseudo, verb))
    return hand


def positions(hand: Hand) -> dict[str, str]:
    """BTN/SB/BB/CO from the dealt players only (PRD 10.4).

    M9-3: anchored on the posted blinds; the button is the dealt player just
    before the small blind (or before the big blind when the small blind is
    dead). Falls back to the announced button when no big blind was posted.
    """
    dealt = [hand.seats[s] for s in sorted(hand.seats) if hand.seats[s] in hand.dealt]
    n = len(dealt)
    if n < 2:
        return {}
    bb, sb = hand.big_blind, hand.small_blind
    if bb in dealt:
        b = dealt.index(bb)
        if sb is not None and sb in dealt:
            if dealt[(b - 1) % n] != sb:
                return {}
            start = (b - 1) % n if n == 2 else (b - 2) % n
        else:
            sb = None
            start = (b - 1) % n
    else:
        if hand.button is None or hand.seats.get(hand.button) not in dealt:
            return {}
        start = dealt.index(hand.seats[hand.button])
        sb = dealt[(start + 1) % n] if n > 2 else None
        bb = dealt[(start + 2) % n] if n > 2 else dealt[(start + 1) % n]
    ring = dealt[start:] + dealt[:start]
    if n == 2:
        return {ring[0]: "BTN", ring[1]: "BB"}  # heads-up: button is also the SB
    out = {ring[0]: "BTN", bb: "BB"}
    if sb is not None:
        out[sb] = "SB"
    # Table size counts the empty small blind seat; from 4 seats, CO before BTN.
    if n + (0 if sb is not None else 1) >= 4 and ring[-1] not in out:
        out[ring[-1]] = "CO"
    return out


def preflop_steps(hand: Hand) -> list[Step]:
    steps, raises, entrants, folds_only = [], 0, set(), True
    for pseudo, verb in hand.actions.get("pre", []):
        steps.append(Step(pseudo, verb, raises, frozenset(entrants), folds_only))
        if verb == "raises":
            raises += 1
            entrants.add(pseudo)
        elif verb == "calls":
            entrants.add(pseudo)
        if verb != "folds":
            folds_only = False
    return steps


def hero_flags(hand: Hand) -> dict[str, tuple[bool, bool]]:
    """(opportunity, action) per stat code, for the Hero, per PRD 10.2."""
    hero = hand.hero
    flags = {code: (False, False) for code, _, _ in STATS}
    steps = preflop_steps(hand)
    mine = [s for s in steps if s.pseudo == hero]
    pos = positions(hand)
    hero_pos = pos.get(hero)

    if mine:
        flags["VPIP"] = (True, any(s.verb in ("calls", "raises") for s in mine))
        flags["PFR"] = (True, any(s.verb == "raises" for s in mine))
        first = mine[0]
        if first.folds_only_before:
            flags["RFI"] = (True, first.verb == "raises")
            if hero_pos in STEAL_POSITIONS:
                flags["ATS"] = (True, first.verb == "raises")
        facing_one = next((s for s in mine if s.raises_before == 1), None)
        if facing_one:
            flags["3B"] = (True, facing_one.verb == "raises")
        if first.raises_before == 0 and first.verb == "raises":
            facing_3bet = next((s for s in mine if s.raises_before == 2), None)
            if facing_3bet:
                flags["F3B"] = (True, facing_3bet.verb == "folds")
        if hero_pos in ("SB", "BB"):
            opener = next((s for s in steps if s.raises_before == 0 and s.verb == "raises"), None)
            if (
                opener
                and opener.folds_only_before
                and pos.get(opener.pseudo) in STEAL_POSITIONS
            ):
                defend = next(
                    (
                        s
                        for s in mine
                        if s.raises_before == 1 and s.entrants_before == frozenset({opener.pseudo})
                    ),
                    None,
                )
                if defend:
                    flags["FSTEAL"] = (True, defend.verb == "folds")
                    flags["RSTEAL"] = (True, defend.verb == "raises")

    folded_pre = any(s.verb == "folds" for s in mine)
    saw_flop = hand.has_flop and hero in hand.dealt and not folded_pre
    if saw_flop:
        raisers = [s.pseudo for s in steps if s.verb == "raises"]
        last_raiser = raisers[-1] if raisers else None
        flop = hand.actions.get("flop", [])
        if last_raiser == hero:
            prior_checks_only = True
            for pseudo, verb in flop:
                if pseudo == hero:
                    if prior_checks_only:
                        flags["CBF"] = (True, verb == "bets")
                    break
                if verb != "checks":
                    prior_checks_only = False
        elif last_raiser is not None:
            # "Face a un c-bet" : la derniere action agressive avant la
            # decision du Hero est le c-bet lui-meme (une relance entre les
            # deux fait sortir de l'opportunite, convention des trackers).
            cbet_seen = False
            for pseudo, verb in flop:
                if not cbet_seen:
                    if verb == "bets":
                        if pseudo != last_raiser:
                            break  # first flop bet is not a c-bet
                        cbet_seen = True
                    continue
                if pseudo == hero:
                    flags["FCBF"] = (True, verb == "folds")
                    break
                if verb == "raises":
                    break
        folded_ever = any(
            p == hero and v == "folds" for acts in hand.actions.values() for p, v in acts
        )
        went_sd = hand.has_showdown and not folded_ever
        flags["WTSD"] = (True, went_sd)
        if went_sd:
            flags["WSD"] = (True, hero in hand.collected)
    return flags


def read_hands(history_dirs: list[str]) -> dict[str, Hand]:
    hands: dict[str, Hand] = {}
    for directory in history_dirs:
        for path in glob.glob(os.path.join(directory, "**", "*.txt"), recursive=True):
            if path.lower().endswith("_summary.txt"):
                continue
            with open(path, encoding="utf-8", errors="replace") as f:
                text = f.read()
            for block in text.split("\n\n\n"):
                hand = parse_hand(block.strip("\n"))
                if hand and hand.hero:
                    hands[hand.hand_id] = hand
    return hands


def graphite_flags(db_path: str) -> dict[str, dict[str, tuple[bool, bool]]]:
    conn = sqlite3.connect(f"file:{db_path}?mode=ro", uri=True)
    cols = sorted({c for _, o, a in STATS for c in (o, a)})
    rows = conn.execute(
        f"SELECT h.room_hand_id, {', '.join('hp.' + c for c in cols)} "
        "FROM hand_players hp JOIN hands h ON h.id = hp.hand_id WHERE hp.is_hero = 1"
    )
    out = {}
    for row in rows:
        values = dict(zip(cols, row[1:]))
        out[row[0]] = {
            code: (bool(values[o]), bool(values[o]) and bool(values[a])) for code, o, a in STATS
        }
    return out


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--db", required=True)
    parser.add_argument("--history", required=True, action="append")
    parser.add_argument("--examples", type=int, default=0)
    args = parser.parse_args()

    raw = read_hands(args.history)
    stored = graphite_flags(args.db)
    common = sorted(set(raw) & set(stored))
    print(f"mains lues dans les fichiers : {len(raw)}")
    print(f"mains Hero en base           : {len(stored)}")
    print(f"mains comparees              : {len(common)}\n")

    header = f"{'stat':<7} {'Graphite':>20} {'script':>20} {'ecart':>7} {'mains en desaccord':>20}"
    print(header)
    print("-" * len(header))
    worst = 0.0
    for code, _, _ in STATS:
        g_opp = g_act = s_opp = s_act = 0
        mismatches = []
        for hand_id in common:
            g = stored[hand_id][code]
            s = hero_flags(raw[hand_id])[code]
            g_opp += g[0]
            g_act += g[1]
            s_opp += s[0]
            s_act += s[1]
            if g != s:
                mismatches.append(hand_id)
        g_pct = 100 * g_act / g_opp if g_opp else 0.0
        s_pct = 100 * s_act / s_opp if s_opp else 0.0
        gap = abs(g_pct - s_pct)
        worst = max(worst, gap)
        print(
            f"{code:<7} {g_pct:6.2f}% ({g_act:>5}/{g_opp:>5}) {s_pct:6.2f}% ({s_act:>5}/{s_opp:>5})"
            f" {gap:6.2f} {len(mismatches):>20}"
        )
        for hand_id in mismatches[: args.examples]:
            print(f"        ex. {hand_id}  graphite={stored[hand_id][code]}  script={hero_flags(raw[hand_id])[code]}")
    print(f"\necart maximal : {worst:.2f} point(s) (CA M4-8 : < 0,5)")
    return 0 if worst < 0.5 else 1


if __name__ == "__main__":
    sys.exit(main())
