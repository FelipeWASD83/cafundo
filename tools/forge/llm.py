"""Model calls with a disk cache, a cost ledger and a hard spending ceiling."""
import hashlib
import json
import os
import sqlite3
import threading
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORK = ROOT / ".forge"
WORK.mkdir(exist_ok=True)
CEILING = 60.0  # US$, whole project

PRICES = {"claude-haiku-5-5": (0.10, 0.50), "claude-sonnet-5-6": (2.0, 10.0), "gpt-6-luna": (0.10, 0.50), "gpt-6.1-sol": (2.0, 10.0)}
HAIKU, SONNET, LUNA, SOL = PRICES

# Who answers when the account of the other company has no credit left.
INSTEAD = {LUNA: HAIKU, SOL: SONNET}
_dry = set()

_lock = threading.Lock()
_db = sqlite3.connect(WORK / "llm.sqlite", check_same_thread=False, timeout=60)
_db.execute("create table if not exists calls (key text primary key, model text, answer text, cost real, tag text)")


def _keys():
    """OPENAI_API_KEY and ANTHROPIC_API_KEY, from the file named by CAFUNDO_KEYS or from .env. Only the paid steps need them."""
    path = Path(os.environ.get("CAFUNDO_KEYS", ROOT / ".env"))
    if not path.is_file():
        return {}
    pairs = (l.strip().split("=", 1) for l in path.read_text(encoding="utf-8").splitlines() if "=" in l and not l.startswith("#"))
    return {k.strip().removesuffix("_TESTE"): v for k, v in pairs}


_env = _keys()


def spent():
    with _lock:
        return _db.execute("select coalesce(sum(cost), 0) from calls").fetchone()[0]


def ask(model, prompt, system="", effort="none", max_tokens=8000, tag="", salt=""):
    key = hashlib.sha256(json.dumps([model, system, prompt, effort, salt]).encode()).hexdigest()
    with _lock:
        row = _db.execute("select answer from calls where key = ?", (key,)).fetchone()
    if row:
        return row[0]
    if spent() > CEILING:
        raise SystemExit("Spending ceiling reached")
    if model in _dry:
        return ask(INSTEAD[model], prompt, system, effort, max_tokens, tag, salt + "instead")
    if model.startswith("gpt"):
        url = "https://api.openai.com/v1/responses"
        head = {"authorization": "Bearer " + _env["OPENAI_API_KEY"]}
        body = {"model": model, "input": prompt, "reasoning": {"effort": effort}, "max_output_tokens": max_tokens}
        if system:
            body["instructions"] = system
    else:
        url = "https://api.anthropic.com/v1/messages"
        head = {"x-api-key": _env["ANTHROPIC_API_KEY"], "anthropic-version": "2023-06-01"}
        body = {"model": model, "max_tokens": max_tokens, "messages": [{"role": "user", "content": prompt}]}
        if effort != "none":
            body["thinking"] = {"type": "adaptive"}
            body["output_config"] = {"effort": effort}
        if system:
            body["system"] = system
    data = None
    for attempt in range(14):
        request = urllib.request.Request(url, json.dumps(body).encode(), {**head, "content-type": "application/json"})
        try:
            data = json.load(urllib.request.urlopen(request, timeout=180))
            break
        except urllib.error.HTTPError as error:
            text = error.read().decode(errors="replace")[:300]
            if "insufficient_quota" in text and model in INSTEAD:
                _dry.update(INSTEAD)
                return ask(model, prompt, system, effort, max_tokens, tag, salt)
            if error.code in (400, 401, 403, 404):
                raise RuntimeError(f"{model}: {error.code} {text}") from None
            wait = error.headers.get("retry-after", "")
            if wait.isdigit():
                time.sleep(min(60, int(wait)))
                continue
        except (urllib.error.URLError, TimeoutError, ConnectionError, json.JSONDecodeError):
            pass
        time.sleep(min(60, 3 * 2**attempt))
    if data is None:
        raise RuntimeError(f"{model}: no answer")
    if model.startswith("gpt"):
        text = "".join(c.get("text", "") for o in data["output"] if o["type"] == "message" for c in o["content"])
        cut = data.get("status") == "incomplete"
    else:
        text = "".join(c.get("text", "") for c in data["content"] if c["type"] == "text")
        cut = data.get("stop_reason") == "max_tokens"
    use = data["usage"]
    price = PRICES[model]
    cost = (use["input_tokens"] * price[0] + use["output_tokens"] * price[1]) / 1e6
    if cut:
        text += "\n#CUT"
    with _lock:
        _db.execute("insert or replace into calls values (?, ?, ?, ?, ?)", (key, model, text, cost, tag))
        _db.commit()
    return text


def many(jobs, workers=16):
    """Runs functions in parallel, keeps the order, and gives None (with a line on screen) for the ones that fail."""
    def run(job):
        try:
            return job()
        except Exception as error:  # noqa: BLE001
            print("  ! ", str(error)[:200])
            return None
    with ThreadPoolExecutor(workers) as pool:
        return list(pool.map(run, jobs))
