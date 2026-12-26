"""Runs every stage for groups of questions, so that finished groups can be reviewed while the others are made.

    python run.py [ids or packs...]
"""
import sys
import time

import forge
import merge
import rank
from llm import many, spent

GROUP, LINES = 4, 8     # small groups side by side: while one waits for a model the others use another


def through(part):
    start = time.time()
    for name, stage in (("crowd", lambda: forge.stage_crowd([q for q in part if forge.read("crowd", q.id) is None])),
                        ("gather", lambda: forge.stage_gather([q for q in part if forge.read("lists", q.id) is None])),
                        ("judge", lambda: forge.stage_judge(part)),
                        ("merge", lambda: [merge.merge(q) for q in part]),
                        ("rank", lambda: many([lambda q=q: rank.rank_one(q) for q in part if ready(q)], 4))):
        try:
            stage()
        except Exception as error:  # one bad answer must not stop the night
            print(name, "failed:", repr(error)[:300], flush=True)
    global count
    count += len(part)
    print(f"{count} in {time.time() - start:.0f}s, US$ {spent():.2f}: {' '.join(q.id for q in part)}", flush=True)


def ready(q):
    return q.exact or q.city is not None or (forge.read("judge", q.id) or {}).get("version") == 2


count = 0


def main():
    wanted = set(sys.argv[1:])
    qs = [q for q in forge.QUESTIONS if not wanted or q.id in wanted or q.pack in wanted]
    qs = [q for q in qs if (forge.read("rank", q.id) or {}).get("version") != 2]
    print(len(qs), "questions to do", flush=True)
    parts = [qs[i:i + GROUP] for i in range(0, len(qs), GROUP)]
    many([lambda p=p: through(p) for p in parts], LINES)
    left = [q.id for q in qs if (forge.read("rank", q.id) or {}).get("version") != 2]
    print("done, left:", left, flush=True)


if __name__ == "__main__":
    main()
