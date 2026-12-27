#!/usr/bin/env python3
"""HTTP contract tests for the Rust Sorting Hat (NFR-Q4).

    python3 conformance/run.py http://127.0.0.1:3000

They only talk HTTP, so they work for any implementation. Python's standard library is enough.
The contract is described in conformance/README.md.
"""

import datetime
import gzip
import html
import json
import re
import socket
import sys
import time
from http.client import HTTPConnection, HTTPSConnection
from pathlib import Path
from urllib.parse import urlencode, urlsplit

FIXTURES = Path(__file__).parent / "fixtures"
STANDARD_ITEMS = 40
SECURITY_HEADERS = {
    "content-security-policy": ["default-src 'self'", "script-src 'self'", "style-src 'self'",
                                "frame-ancestors 'none'", "base-uri 'none'", "form-action 'self'"],
    "x-content-type-options": ["nosniff"],
    "referrer-policy": ["same-origin"],
    "permissions-policy": ["camera=()", "microphone=()", "geolocation=()"],
    "cross-origin-opener-policy": ["same-origin"],
}
DARK_NAMES = ["machiavel", "narcissis", "psychopath", "dark triad"]
AVOIDED_WORDS = DARK_NAMES + ["manipulat", "evil", "neurotic"]


def load(name):
    return json.loads((FIXTURES / name).read_text(encoding="utf-8"))


class Failed(Exception):
    pass


def expect(condition, message):
    if not condition:
        raise Failed(message)


def equal(actual, wanted, what):
    expect(actual == wanted, f"{what}: got {actual!r}, expected {wanted!r}")


# ── Talking to the server ──────────────────────────────────────────────────────────────────────

class Response:
    def __init__(self, raw, body):
        self.status = raw.status
        self.headers = {name.lower(): value for name, value in raw.getheaders()}
        self.body = body

    @property
    def html(self):
        return html.unescape(self.body.decode("utf-8"))


class Server:
    def __init__(self, url):
        self.url = urlsplit(url)
        self.connection = None

    def connect(self):
        kind = HTTPSConnection if self.url.scheme == "https" else HTTPConnection
        return kind(self.url.netloc, timeout=30)

    def request(self, method, path, form=None, headers=None):
        """Every response, whatever it is, must be stateless and carry the security headers."""
        headers = dict(headers or {})
        body = None
        if form is not None:
            body = form if isinstance(form, (str, bytes)) else urlencode(form)
            headers.setdefault("Content-Type", "application/x-www-form-urlencoded")
        for attempt in (1, 2):
            self.connection = self.connection or self.connect()
            try:
                self.connection.request(method, path, body, headers)
                raw = self.connection.getresponse()
                response = Response(raw, raw.read())
                break
            except (ConnectionError, OSError):
                # The server may close an idle connection, so one fresh try is fair.
                self.connection.close()
                self.connection = None
                if attempt == 2:
                    raise
        where = f"{method} {path}"
        expect("set-cookie" not in response.headers, f"{where} sets a cookie")
        for name, parts in SECURITY_HEADERS.items():
            value = response.headers.get(name, "")
            for part in parts:
                expect(part in value, f"{where}: {name} lacks {part!r}")
        expect("unsafe" not in response.headers["content-security-policy"], f"{where}: unsafe CSP")
        return response

    def get(self, path, status=200, headers=None):
        response = self.request("GET", path, headers=headers)
        equal(response.status, status, f"GET {path}")
        return response

    def post(self, path, form, status=200, htmx=False, headers=None):
        headers = {**(headers or {}), **({"HX-Request": "true"} if htmx else {})}
        response = self.request("POST", path, form, headers)
        equal(response.status, status, f"POST {path} {str(form)[:80]}")
        return response


# ── Reading the pages (the hooks listed in README.md) ──────────────────────────────────────────

def hidden(page, name):
    found = re.search(rf'<input type="hidden" name="{name}" value="([^"]*)">', page)
    expect(found, f"no hidden field {name!r}")
    return found.group(1)


def state(page):
    return {"m": hidden(page, "m"), "a": hidden(page, "a")}


def section(page, element_id):
    found = re.search(rf'<section[^>]* id="{element_id}".*?</section>', page, re.S)
    return found.group(0) if found else None


def is_whole_page(page):
    return "<!doctype html>" in page.lower()


def lower_first(text):
    """The statement continues a sentence, so its first letter may be in lower case."""
    return text[1:]


# ── The checks ─────────────────────────────────────────────────────────────────────────────────

CHECKS = []


def check(requirement):
    def register(function):
        CHECKS.append((requirement, function))
        return function
    return register


@check("FR-18")
def healthz_answers_ok(server):
    equal(server.get("/healthz").body, b"ok", "body")


@check("FR-01, NFR-E1")
def landing_page_leads_to_the_age_gate(server):
    page = server.get("/").html
    for part in ['href="/start"', 'href="/about"', "6–8 minutes", "This sorting is for fun."]:
        expect(part in page, f"{part!r} is missing")
    expect("Extended" not in page, "the landing page mentions the Extended version")


@check("FR-12, NFR-E1")
def about_page_cites_its_sources(server):
    page = server.get("/about").html
    for part in ["10.1371/journal.pone.0336123", "10.1525/collabra.240", "Big Five", "HEXACO", "VIA",
                 "International Personality Item Pool", "DSM-5", "Limitations",
                 "not affiliated with or endorsed by", "This sorting is for fun."]:
        expect(part in page, f"{part!r} is missing")


@check("FR-32")
def short_explanations_are_in_plain_view(server):
    expect("What kind of test is this?" in server.get("/").html, "the landing page lacks its short explanation")
    summary = section(server.get("/about").html, "minute")
    for part in ["Big Five", "MBTI", "DSM-5"]:
        expect(part in (summary or ""), f"{part!r} is missing in the summary of /about")
    for case in load("results.json")[:10]:
        explain = section(server.get(f"/r/{case['code']}").html, "explain")
        traits = 10 if case["mode"] == "x" else 7
        expect(f"{traits} trait scores" in (explain or ""), f"{case['name']}: the result does not explain itself")


@check("FR-21")
def age_gate_is_neutral(server):
    page = server.get("/start").html
    expect('name="bm"' in page and 'name="by"' in page, "a field is missing")
    expect("selected" not in page, "a month is selected already")
    no_adult_wording(page)


def no_adult_wording(page):
    for word in ["adult", "extended", "dark", "18+", "under 18"]:
        expect(word not in page.lower(), f"{word!r} is on the page")


def birth(age_this_year, month=1):
    """The runner and the server must agree on the date, so both use UTC."""
    today = datetime.datetime.now(datetime.timezone.utc)
    return {"bm": month, "by": today.year - age_this_year}


@check("FR-21")
def minors_go_straight_to_question_one(server):
    today = datetime.datetime.now(datetime.timezone.utc)
    # The month of the 18th birthday counts as not yet 18.
    for form in [birth(17), birth(10), birth(18, today.month)]:
        page = server.post("/start", form).html
        equal(state(page), {"m": "s", "a": ""}, "state")
        expect("1 of 41" in page, "not the first question")
        no_adult_wording(page)


@check("FR-22")
def adults_choose_a_version(server):
    page = server.post("/start", birth(19)).html
    expect('name="v" value="s"' in page and 'name="v" value="x"' in page, "a version is missing")
    expect("casual sex" in page and "aren't stored" in page, "the content notice is missing")
    for version, total in load("quiz.json")["questions"].items():
        page = server.post("/start/version", {"v": version}).html
        equal(state(page), {"m": version, "a": ""}, "state")
        expect(f"1 of {total}" in page, f"not question 1 of {total}")


@check("FR-27")
def implausible_births_are_refused_without_an_echo(server):
    this_year = datetime.datetime.now(datetime.timezone.utc).year
    for form in ["", "bm=&by=", "bm=5", "bm=13&by=1987", "bm=0&by=1987", "bm=5&by=87", "bm=5&by=%2B1987",
                 "bm=owl&by=1987", f"bm=1&by={this_year + 1}", f"bm=1&by={this_year - 121}"]:
        page = server.post("/start", form, status=400).html
        expect('name="bm"' in page, f"{form!r} does not show the form again")
        expect("1987" not in page, f"{form!r} is echoed")
        no_adult_wording(page)


@check("FR-02, FR-04, FR-09, FR-13, FR-14, FR-23")
def every_golden_answer_set_can_be_played(server):
    for case in load("results.json")[:10]:
        for htmx in (False, True):
            play(server, case, htmx)


def play(server, case, htmx):
    """Plays a whole quiz with nothing but what each page contains."""
    quiz = load("quiz.json")
    total = quiz["questions"][case["mode"]]
    items = quiz["standard"]["items"] + (quiz["dark"]["items"] if case["mode"] == "x" else [])
    page = server.post("/start/version", {"v": case["mode"]}).html

    for index, (item, digit) in enumerate(zip(items, case["answers"])):
        where = f"{case['name']}, question {index + 1}"
        labels = quiz["standard" if index < STANDARD_ITEMS else "dark"]["labels"]
        equal(state(page), {"m": case["mode"], "a": case["answers"][:index]}, where)
        for part in [f"{index + 1} of {total}", lower_first(item["text"]), item["source"], *labels]:
            expect(part in page, f"{where}: {part!r} is missing")
        if index < STANDARD_ITEMS:
            expect("Generally or typically, I…" in page, f"{where}: the stem is missing")
        page = answer(server, page, {"v": digit}, htmx)
        if case["mode"] == "x" and index + 1 == STANDARD_ITEMS:
            expect('name="v"' not in page, "the interlude asks a question")
            page = answer(server, page, {}, htmx)

    for part in [f"{total} of {total}", *(f'name="c" value="{choice}"' for choice in range(5))]:
        expect(part in page, f"{case['name']}, the Hat's Question: {part!r} is missing")
    form = {**state(page), "c": case["choice"]}
    response = server.post("/quiz/answer", form, status=200 if htmx else 303, htmx=htmx)
    target = response.headers.get("hx-redirect" if htmx else "location")
    equal(target, f"/r/{case['code']}", f"{case['name']}: result address")


def answer(server, page, form, htmx):
    page = server.post("/quiz/answer", {**state(page), **form}, htmx=htmx).html
    equal(is_whole_page(page), not htmx, "whole page")
    return page


@check("FR-05")
def back_marks_the_earlier_answer(server):
    for mode, answers, number, total in [("s", "134", 3, 41), ("s", "2" * 40, 40, 41),
                                         ("x", "2" * 40, 40, 68), ("x", "4" * 67, 67, 68)]:
        page = server.post("/quiz/back", {"m": mode, "a": answers}, htmx=True).html
        equal(state(page), {"m": mode, "a": answers[:-1]}, "state")
        expect(f"{number} of {total}" in page, f"not question {number}")
        marked = re.findall(r'<button[^>]*value="(\d)"[^>]*class="selected"', page)
        equal(marked, [answers[-1]], "marked answer")
    page = server.post("/quiz/back", {"m": "s", "a": "1"}).html
    expect("/quiz/back" not in page, "the first question has a Back button")


@check("FR-28")
def the_next_card_never_depends_on_the_answer(server):
    for mode, items in [("s", 40), ("x", 67)]:
        for answered in range(items):
            before = "3" * answered
            cards = set()
            for digit in "12345":
                form = {"m": mode, "a": before, "v": digit}
                card = server.post("/quiz/answer", form, htmx=True).html
                cards.add(card.replace(f'name="a" value="{before}{digit}"', ""))
            equal(len(cards), 1, f"different cards after question {answered + 1} ({mode})")


@check("FR-29, NFR-A4")
def the_hall_is_outside_the_card(server):
    page = server.post("/start/version", {"v": "s"}).html
    expect('class="hall" aria-hidden="true"' in page, "no hall")
    expect('type="checkbox" id="still"' in page, "no pause control")
    card = section(page, "card")
    expect(card and 'aria-live="polite"' in card, "the card is not a live region")
    expect('class="hall"' not in card, "the hall is inside the card")


@check("FR-17, NFR-S3")
def invalid_quiz_state_is_refused(server):
    forty, sixty_seven = "3" * 40, "3" * 67
    for form in ["", "m=s", "a=1&v=1", "m=q&a=1&v=1", "m=s&a=&v=0", "m=s&a=&v=6", "m=s&a=&v=owl",
                 "m=s&a=&v=-1", "m=s&a=", "m=s&a=60&v=1", "m=s&a=1&c=1", "m=s&a=1&v=1&c=1",
                 f"m=s&a={forty}&v=1", f"m=s&a={forty}", f"m=s&a={forty}&c=5", f"m=s&a={forty}3&c=1",
                 f"m=x&a={forty}&c=1", f"m=x&a={sixty_seven}&v=1", b"m=s&a=%FF&v=1"]:
        themed(server.post("/quiz/answer", form, status=400))
    for form in ["", "m=s&a=", "m=s&a=9", "a=1"]:
        themed(server.post("/quiz/back", form, status=400))
    for form in ["", "v=q", "v="]:
        themed(server.post("/start/version", form, status=400))


def themed(response):
    expect('href="/"' in response.html and "<h1" in response.html, "the error page is not themed")


@check("NFR-S3")
def a_body_over_4_kb_is_refused(server):
    for path in ["/start", "/start/version", "/quiz/answer", "/quiz/back"]:
        themed(server.post(path, "m=s&a=" + "1" * 5000, status=413))


@check("NFR-S4")
def cross_site_posts_are_refused(server):
    own, form = f"{server.url.scheme}://{server.url.netloc}", {"m": "s", "a": "", "v": 3}
    for path in ["/start", "/start/version", "/quiz/answer", "/quiz/back"]:
        for headers in [{"Sec-Fetch-Site": "cross-site"}, {"Sec-Fetch-Site": "same-site"},
                        {"Origin": "https://other.example"}, {"Origin": "null"}]:
            themed(server.post(path, form, status=403, headers=headers))
    for headers in [{"Sec-Fetch-Site": "same-origin"}, {"Sec-Fetch-Site": "none"}, {"Origin": own},
                    {"Origin": "null", "Sec-Fetch-Site": "same-origin"}, {}]:
        server.post("/quiz/answer", form, headers=headers)


@check("FR-17")
def wrong_addresses_and_methods_get_a_themed_page(server):
    for path in ["/no-such-page", "/r", "/r/", "/static/no-such-file.css", "/static/../Cargo.toml"]:
        themed(server.get(path, status=404))
    for path in ["/quiz/answer", "/quiz/back", "/start/version"]:
        themed(server.get(path, status=405))
    refused = server.post("/", "", status=405)
    themed(refused)
    expect("GET" in refused.headers.get("allow", ""), "a 405 does not say what is allowed")
    equal(server.get("/quiz", status=303).headers["location"], "/start", "GET /quiz")


@check("FR-07, FR-08, FR-10, FR-11, FR-20, FR-24, FR-25, FR-26")
def results_show_what_the_fixtures_say(server):
    for case in load("results.json"):
        try:
            compare_result(server.get(f"/r/{case['code']}"), case)
        except Failed as problem:
            raise Failed(f"{case['name']}: {problem}") from None


def compare_result(response, case):
    page, wanted = response.html, case["expected"]
    extended = case["mode"] == "x"
    expect("max-age=" in response.headers.get("cache-control", ""), "not cacheable")

    house = wanted["sorted"]
    title = re.search(r'<h1[^>]* id="house"[^>]*>([^<]+)</h1>', page)
    equal(title and title.group(1).lower(), house, "house")
    others = [name for name in wanted["ranked"] if name != house]
    expect(f"Your second house: {others[0].capitalize()}" in page, "wrong second house")

    # Whole percentages that add up to 100, the sorted house first.
    bars = re.search(r'<ul class="bars">.*?</ul>', page, re.S).group(0)
    shown = re.findall(r'<li data-house="(\w+)".*?class="pct">(\d+) %', bars, re.S)
    equal([name for name, _ in shown], [house, *others], "order of the bars")
    equal(sum(int(share) for _, share in shown), 100, "sum of the bars")
    for name, share in shown:
        expect(abs(int(share) - wanted["match_pct"][name]) < 1.01, f"{name} shows {share} %")

    equal("A Hatstall!" in page, wanted["hatstall"], "Hatstall")
    equal("took your wish into account" in page, wanted["choice_used"], "wish")
    equal('id="low-confidence"' in page, wanted["low_effort"], "low-confidence notice")

    traits = wanted["traits"]
    table = re.search(r'<table class="traits">.*?</table>', page, re.S).group(0)
    rows = re.findall(r'<th scope="row">([^<]+).*?class="pct">(\d+) of 100', table, re.S)
    equal([name for name, _ in rows], [t["name"] for t in traits[:7]], "traits")
    for (name, shown_pct), trait in zip(rows, traits):
        percentile(int(shown_pct), trait)
    equal(page.count("<circle cx="), 7, "points on the chart")

    reasons = re.search(r'<ul class="reasons">.*?</ul>', page, re.S).group(0)
    headings = re.findall(r"<h3>([^<]+)</h3>", reasons)
    equal(len(headings), 3, "reasons")
    names = [t["name"] for key in wanted["top_reasons"] for t in traits if t["key"] == key]
    equal(headings[:len(names)], names, "top reasons")

    details = re.search(r"<details.*?</details>", page, re.S).group(0)
    scores = [int(score) for score in re.findall(r"<td[^>]*>(\d)</td></tr>", details)]
    equal(len(scores), len(case["answers"]), "rows in the answer breakdown")
    total = sum(trait["mean"] * items_of(trait["key"]) for trait in traits)
    expect(abs(sum(scores) - total) < 0.01, "the breakdown does not add up to the trait scores")

    expect("This sorting is for fun." in page, "no disclaimer")
    expect('href="/start"' in page, "no way to take it again")
    kind = "published" if extended else "public-domain"
    expect(f"It uses real {kind} personality items" in page, "wrong disclaimer for this mode")
    compare_panels(page, wanted, traits)


def items_of(trait_key):
    return {"E": 6, "A": 6, "C": 6, "ES": 6, "O": 6, "H": 5, "B": 5}.get(trait_key, 9)


def percentile(shown, trait):
    """Rounded and kept between 1 and 99. A tie at .5 may go either way."""
    wanted = min(max(trait["pct"], 1), 99)
    expect(abs(shown - wanted) <= 0.501, f"{trait['name']} shows {shown}, expected {wanted}")


def compare_panels(page, wanted, traits):
    triad, shadow = section(page, "dark-traits"), section(page, "shadow")
    if wanted["shadow"] is None:
        expect(triad is None and shadow is None, "a Standard result has an Extended panel")
        for word in AVOIDED_WORDS:
            expect(word not in page.lower(), f"{word!r} is on a Standard result")
        return
    expect("not a diagnosis" in triad, "the Dark Triad panel lacks its label")
    figures = re.findall(r"<h3>([^<]+)</h3>\s*<p class=\"pct\">(Higher|Lower) than about (\d+) out of 100", triad)
    equal([name for name, _, _ in figures], [t["name"] for t in traits[7:]], "dark traits")
    for (_, side, share), trait in zip(figures, traits[7:]):
        percentile(int(share) if side == "Higher" else 100 - int(share), trait)
    expect("Lore, not science" in shadow, "the Shadow Side lacks its badge")
    expect(f"{wanted['shadow']['name']}</p>" in shadow, "wrong shadow")
    current = re.search(r'aria-current="true">(\w+)<', shadow)
    equal(current and current.group(1).lower(), wanted["shadow"]["intensity"], "intensity")


@check("FR-30")
def every_page_links_to_its_other_languages(server):
    code = load("results.json")[1]["code"]
    for path in ["/", "/start", "/about", f"/r/{code}"]:
        addresses = {lang: localised(lang, path) for lang in ["en", *load("languages.json")]}
        for lang, address in addresses.items():
            page = server.get(address).html
            expect(f'<html lang="{lang}">' in page, f"{address} does not declare its language")
            for other, target in addresses.items():
                expect(f'href="{target}" lang="{other}"' in page, f"{address} does not link to {target}")
    for path in ["/nl/no-such-page", "/id/r/x"]:
        response = server.request("GET", path)
        expect(response.status in (400, 404), f"{path}: {response.status}")
        expect(f'<html lang="{path[1:3]}">' in response.html, f"{path}: the error is in another language")


def localised(lang, path):
    """English has no prefix. The landing page of the others has no slash at the end."""
    return path if lang == "en" else f"/{lang}{path}".rstrip("/")


@check("FR-30")
def the_quiz_can_be_played_in_every_language(server):
    golden = load("results.json")
    for lang, texts in load("languages.json").items():
        for case in (golden[1], golden[7]):
            play_in(server, lang, texts, case)


def play_in(server, lang, texts, case):
    items = texts["standard"]["items"] + (texts["dark"]["items"] if case["mode"] == "x" else [])
    page = server.post(f"/{lang}/start/version", {"v": case["mode"]}).html
    for index, (item, digit) in enumerate(zip(items, case["answers"])):
        labels = texts["standard" if index < STANDARD_ITEMS else "dark"]["labels"]
        stem = [texts["stem"]] if index < STANDARD_ITEMS else []
        for part in [lower_first(item["text"]), item["translator"], *labels, *stem]:
            expect(part in page, f"{lang}, question {index + 1}: {part!r} is missing")
        page = server.post(f"/{lang}/quiz/answer", {**state(page), "v": digit}).html
        if case["mode"] == "x" and index + 1 == STANDARD_ITEMS:
            page = server.post(f"/{lang}/quiz/answer", state(page)).html
    form = {**state(page), "c": case["choice"]}
    target = server.post(f"/{lang}/quiz/answer", form, status=303).headers.get("location")
    equal(target, f"/{lang}/r/{case['code']}", "result address")


@check("FR-30")
def changing_the_language_keeps_the_answers(server):
    for mode, answers in [("s", ""), ("s", "1234"), ("s", "3" * 40), ("x", "2" * 40), ("x", "5" * 67)]:
        for prefix in ["", *(f"/{lang}" for lang in load("languages.json"))]:
            page = server.post(f"{prefix}/quiz/language", {"m": mode, "a": answers}).html
            equal(state(page), {"m": mode, "a": answers}, "state")
            expect(f'action="{prefix}/quiz/answer"' in page, "the quiz goes on in another language")


@check("FR-30, FR-09")
def a_result_has_the_same_numbers_in_every_language(server):
    def numbers(page):
        return re.findall(r'<rect width="(\d+)%"', page), re.findall(r'data-house="(\w+)"', page)

    for case in load("results.json"):
        english = numbers(server.get(f"/r/{case['code']}").html)
        for lang, texts in load("languages.json").items():
            page = server.get(f"/{lang}/r/{case['code']}").html
            equal(numbers(page), english, f"{case['name']} in {lang}")
            heading = re.search(r'id="house"[^>]*>([^<]+)', page).group(1)
            expect(heading in texts["houses"], f"{heading!r} is not a house in {lang}")
            table = re.search(r'<table class="traits">.*?</table>', page, re.S).group(0)
            equal(re.findall(r'<th scope="row">([^<]+)', table), texts["traits"][:7], f"traits in {lang}")


@check("FR-09")
def a_result_is_the_same_every_time(server):
    path = f"/r/{load('results.json')[1]['code']}"
    equal(server.get(path).body, server.get(path).body, "second visit")


@check("FR-17, FR-24")
def broken_codes_are_refused(server):
    codes = [(case["why"], case["code"]) for case in load("invalid-codes.json")]
    for why, code in codes + [("not UTF-8", "%FF"), ("very long", "A" * 2000)]:
        response = server.request("GET", f"/r/{code}")
        equal(response.status, 400, why)
        themed(response)


@check("NFR-S1, NFR-S2")
def pages_load_nothing_from_elsewhere(server):
    for path in pages():
        page = server.get(path).html
        for address in loaded_files(page):
            expect(address.startswith("/static/"), f"{path} loads {address}")
        for inline in ["<script>", "<style", 'style="', "onclick="]:
            expect(inline not in page, f"{path} contains {inline}, which the CSP blocks")


def pages():
    golden = load("results.json")
    return ["/", "/start", "/about"] + [f"/r/{case['code']}" for case in (golden[1], golden[7])]


def loaded_files(page):
    links = re.findall(r'<link[^>]*href="([^"]+)"', page)
    return links + re.findall(r'\ssrc="([^"]+)"', page)


@check("NFR-S2")
def static_files_are_cached_for_ever(server):
    addresses = {address for path in pages() for address in loaded_files(server.get(path).html)}
    for sheet in [address for address in addresses if ".css" in address]:
        inside = re.findall(r'url\("([^"]+)"\)', server.get(sheet).html)
        expect(inside or "/app.css" not in sheet, "no pictures in app.css")
        addresses.update(url for url in inside if not url.startswith("data:"))
    for address in sorted(addresses):
        expect(address.startswith("/static/"), f"{address} is loaded from elsewhere")
        response = server.get(address)
        expect("immutable" in response.headers.get("cache-control", ""), f"{address} is not immutable")
        etag = response.headers.get("etag")
        expect(etag, f"{address} has no ETag")
        equal(server.get(address, 304, {"If-None-Match": etag}).body, b"", "body of a 304")
        plain = server.get(address.split("?")[0])
        expect("immutable" not in plain.headers["cache-control"], f"{address} without its hash is immutable")


@check("NFR-P7")
def text_is_compressed(server):
    for path in pages():
        response = server.get(path, headers={"Accept-Encoding": "gzip"})
        equal(response.headers.get("content-encoding"), "gzip", f"{path} encoding")
        equal(gzip.decompress(response.body), server.get(path).body, f"{path} unpacked")


@check("NFR-S3")
def a_request_that_stalls_is_ended(server):
    if server.url.scheme == "https":
        return
    port = server.url.port or 80
    with socket.create_connection((server.url.hostname, port), timeout=20) as stalled:
        stalled.sendall(b"POST /quiz/answer HTTP/1.1\r\nHost: hat.example\r\nContent-Length: 100\r\n"
                        b"Content-Type: application/x-www-form-urlencoded\r\n\r\nm=s&a=")
        started = time.monotonic()
        equal(stalled.recv(12), b"HTTP/1.1 408", "answer to a stalled request")
        expect(9 <= time.monotonic() - started <= 12, "not after 10 seconds")


def main():
    if len(sys.argv) != 2 or "://" not in sys.argv[1]:
        sys.exit("usage: run.py http://127.0.0.1:3000")
    server = Server(sys.argv[1])
    try:
        server.connect().connect()
    except OSError as problem:
        sys.exit(f"no server at {sys.argv[1]}: {problem}")
    failures = 0
    for requirement, function in CHECKS:
        name = function.__name__.replace("_", " ")
        try:
            function(server)
            print(f"  ok    {name}  [{requirement}]")
        except Exception as problem:  # A broken page may fail in any way. The next check still runs.
            failures += 1
            print(f"  FAIL  {name}  [{requirement}]\n        {type(problem).__name__}: {problem}")
    print(f"\n{len(CHECKS) - failures} of {len(CHECKS)} checks passed")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
