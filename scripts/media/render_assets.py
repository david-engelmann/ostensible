#!/usr/bin/env python3
"""Deterministic brand SVG, icon PNG, social preview PNG, and real-output money-shot GIF generator for ostensible."""

from __future__ import annotations

import argparse
import json
import os
from pathlib import Path
import shutil
import struct
import subprocess
import tempfile
import xml.etree.ElementTree as ET

REPO_ROOT = Path(__file__).resolve().parents[2]
DOCS_MEDIA = REPO_ROOT / "docs" / "media"
VERSION = "0.30.0"
VERSION_TAG = f"v{VERSION}"

THEMES = {
    "dark": {
        "bg0": "#0c0d10",
        "bg1": "#111318",
        "bg2": "#090a0d",
        "surface": "#14161c",
        "surface2": "#1b1e27",
        "frame": "#2a2f3d",
        "stroke": "#33394a",
        "title": "#f8fafc",
        "head": "#e5e7eb",
        "body": "#cbd5e1",
        "muted": "#9ca3af",
        "accent": "#f43f5e",
        "accent2": "#38bdf8",
        "rose_bg": "#32101a",
        "rose_ink": "#fb7185",
        "amber_bg": "#2a1f08",
        "amber_ink": "#fbbf24",
        "green_bg": "#0b291d",
        "green_ink": "#34d399",
        "red_bg": "#321318",
        "red_ink": "#f87171",
        "blue_bg": "#0d2538",
        "blue_ink": "#7dd3fc",
    },
    "light": {
        "bg0": "#f7f6f2",
        "bg1": "#f1efe8",
        "bg2": "#e5e2d9",
        "surface": "#ffffff",
        "surface2": "#f3f1eb",
        "frame": "#d6d1c4",
        "stroke": "#d1ccc0",
        "title": "#111827",
        "head": "#1f2937",
        "body": "#374151",
        "muted": "#6b7280",
        "accent": "#be123c",
        "accent2": "#0284c7",
        "rose_bg": "#ffe4e6",
        "rose_ink": "#be123c",
        "amber_bg": "#fef3c7",
        "amber_ink": "#b45309",
        "green_bg": "#dcfce7",
        "green_ink": "#047857",
        "red_bg": "#fee2e2",
        "red_ink": "#b91c1c",
        "blue_bg": "#e0f2fe",
        "blue_ink": "#0369a1",
    },
}

FONT_SANS = "'Inter', system-ui, -apple-system, BlinkMacSystemFont, 'Segoe UI', Helvetica, Arial, sans-serif"
FONT_MONO = "'JetBrains Mono', 'SFMono-Regular', ui-monospace, Menlo, Consolas, monospace"


def render_icon_svg() -> str:
    return """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" width="512" height="512" role="img" aria-label="ostensible icon">
  <title>ostensible icon</title>
  <defs>
    <linearGradient id="bg" x1="0%" y1="0%" x2="100%" y2="100%">
      <stop offset="0%" stop-color="#171920"/>
      <stop offset="100%" stop-color="#0b0c0f"/>
    </linearGradient>
    <radialGradient id="glow" cx="50%" cy="44%" r="54%">
      <stop offset="0%" stop-color="#f43f5e" stop-opacity="0.28"/>
      <stop offset="100%" stop-color="#f43f5e" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <rect x="16" y="16" width="480" height="480" rx="112" fill="url(#bg)" stroke="#2f3545" stroke-width="6"/>
  <rect x="16" y="16" width="480" height="480" rx="112" fill="url(#glow)"/>
  <circle cx="256" cy="256" r="144" fill="#231017" fill-opacity="0.72" stroke="#f43f5e" stroke-width="18"/>
  <path d="M188 262 L234 308 L330 202" fill="none" stroke="#34d399" stroke-width="24" stroke-linecap="round" stroke-linejoin="round"/>
  <path d="M352 140 L372 160 M372 140 L352 160" stroke="#fb7185" stroke-width="16" stroke-linecap="round"/>
  <circle cx="362" cy="150" r="34" fill="none" stroke="#fb7185" stroke-width="10"/>
</svg>
"""


def render_lockup_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 402 62" width="402" height="62" role="img" aria-label="ostensible Gate Truth {VERSION_TAG}">
  <title>ostensible {VERSION_TAG} - Gate Truth verification tool</title>
  <g transform="translate(2, 1)">
    <rect x="6" y="8" width="44" height="44" rx="11" fill="{p['surface']}" stroke="{p['accent']}" stroke-width="2.6"/>
    <circle cx="28" cy="30" r="13.5" fill="{p['rose_bg']}" stroke="{p['accent']}" stroke-width="2.2"/>
    <path d="M21 30.5 L26 35.5 L35 25.5" fill="none" stroke="{p['green_ink']}" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>
  </g>
  <text x="64" y="40" fill="{p['title']}" font-family="{FONT_SANS}" font-size="30" font-weight="750" letter-spacing="-0.8">ostensible</text>
  <rect x="224" y="18" width="100" height="25" rx="12.5" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.2"/>
  <circle cx="239" cy="30.5" r="4" fill="{p['accent']}"/>
  <text x="249" y="34.5" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700" letter-spacing="0.6">GATE TRUTH</text>
  <rect x="332" y="18" width="64" height="25" rx="12.5" fill="{p['rose_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="364" y="34.5" text-anchor="middle" fill="{p['rose_ink']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">{VERSION_TAG}</text>
</svg>
"""


def render_hero_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 390" width="960" height="390" role="img" aria-label="ostensible static tautology scan and four-family mutation panel">
  <title>ostensible {VERSION_TAG} static mock tautology scan and four-family pytest mutation panel</title>
  <defs>
    <pattern id="grid-{mode}" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1" fill="{p['stroke']}" opacity="0.45"/>
    </pattern>
  </defs>
  <rect width="960" height="390" rx="20" fill="{p['bg0']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <rect width="960" height="390" rx="20" fill="url(#grid-{mode})"/>
  <text x="30" y="40" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="11.5" font-weight="700" letter-spacing="1.2">FALSIFIABILITY AUDIT  /  OSTENSIBLE {VERSION_TAG}</text>
  <text x="30" y="70" fill="{p['title']}" font-family="{FONT_SANS}" font-size="22" font-weight="750">A green test proves nothing if it cannot fail. <tspan fill="{p['muted']}" font-size="15.5" font-weight="450">Convict mock tautologies and decorative tests.</tspan></text>

  <rect x="28" y="96" width="302" height="232" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.4"/>
  <text x="46" y="122" fill="{p['rose_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">01  STATIC TAUTOLOGY SCAN</text>
  <line x1="46" y1="134" x2="312" y2="134" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="46" y="158" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5">def test_fetch_returns_mock():</text>
  <text x="46" y="176" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5">  c = Mock()</text>
  <text x="46" y="194" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10.5">  c.fetch.return_value = 42</text>
  <rect x="44" y="205" width="268" height="22" rx="5" fill="{p['red_bg']}"/>
  <text x="50" y="220" fill="{p['red_ink']}" font-family="{FONT_MONO}" font-size="10.5">! assert c.fetch() == 42</text>
  <rect x="44" y="238" width="268" height="76" rx="8" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="56" y="258" fill="{p['amber_ink']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">mock_return_value</text>
  <text x="56" y="276" fill="{p['body']}" font-family="{FONT_SANS}" font-size="11.5">Zero Python execution. Walks</text>
  <text x="56" y="294" fill="{p['body']}" font-family="{FONT_SANS}" font-size="11.5">conftest.py &amp; yield chains.</text>

  <path d="M333 212 H343 M339 208 L343 212 L339 216" stroke="{p['accent']}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="346" y="96" width="272" height="232" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.4"/>
  <text x="364" y="122" fill="{p['accent2']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">02  4-FAMILY MUTATION PANEL</text>
  <line x1="364" y1="134" x2="600" y2="134" stroke="{p['stroke']}" stroke-width="1"/>
  <rect x="364" y="148" width="236" height="36" rx="8" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="376" y="164" fill="{p['title']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">return_none</text>
  <text x="376" y="178" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="9.5">return x + 1 -&gt; return None</text>
  <rect x="364" y="191" width="236" height="36" rx="8" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="376" y="207" fill="{p['title']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">compare_invert</text>
  <text x="376" y="221" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="9.5">age &gt;= 18 -&gt; age &lt; 18</text>
  <rect x="364" y="234" width="236" height="36" rx="8" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="376" y="250" fill="{p['title']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">bool_negate &amp; constant_shift</text>
  <text x="376" y="264" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="9.5">True -&gt; False  |  18 -&gt; 19 / 17</text>
  <text x="364" y="294" fill="{p['body']}" font-family="{FONT_SANS}" font-size="11.5">Batched JUnit scratch copies</text>
  <text x="364" y="311" fill="{p['body']}" font-family="{FONT_SANS}" font-size="11.5">PGID-killed at --timeout / SIGTERM</text>

  <path d="M621 212 H631 M627 208 L631 212 L627 216" stroke="{p['accent']}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="634" y="96" width="298" height="232" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.4"/>
  <text x="652" y="122" fill="{p['rose_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">03  PER-TEST VERDICTS</text>
  <line x1="652" y1="134" x2="914" y2="134" stroke="{p['stroke']}" stroke-width="1"/>

  <rect x="652" y="148" width="262" height="44" rx="9" fill="{p['green_bg']}" stroke="{p['green_ink']}" stroke-width="1.2"/>
  <text x="664" y="166" fill="{p['title']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">test_calc.py</text>
  <text x="902" y="166" text-anchor="end" fill="{p['green_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="750">CAN_FAIL (9/9)</text>
  <text x="664" y="183" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10">every mutant turned red</text>

  <rect x="652" y="202" width="262" height="44" rx="9" fill="{p['red_bg']}" stroke="{p['red_ink']}" stroke-width="1.2"/>
  <text x="664" y="220" fill="{p['title']}" font-family="{FONT_MONO}" font-size="11" font-weight="700">test_greeter.py</text>
  <text x="902" y="220" text-anchor="end" fill="{p['red_ink']}" font-family="{FONT_MONO}" font-size="10.5" font-weight="750">DECORATIVE</text>
  <text x="664" y="237" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="10">walked: return_none greeter.py:2</text>

  <rect x="652" y="256" width="262" height="56" rx="9" fill="{p['rose_bg']}" stroke="{p['rose_ink']}" stroke-width="1.2"/>
  <text x="664" y="278" fill="{p['rose_ink']}" font-family="{FONT_MONO}" font-size="11" font-weight="750">--check -&gt; EXIT 1</text>
  <text x="664" y="298" fill="{p['body']}" font-family="{FONT_MONO}" font-size="10">schema: ostensible-report/3</text>

  <rect x="28" y="342" width="904" height="32" rx="9" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="46" y="362" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="11">500 PyPI pkgs (433,493 tests)  |  99.88% CPython 3.12 parity  |  190 unfalsifiable  |  3.53% dynamic survivors</text>
</svg>
"""


def render_how_it_works_svg(mode: str) -> str:
    p = THEMES[mode]
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 408" width="960" height="408" role="img" aria-label="How ostensible works">
  <title>How ostensible scans tautologies and runs a four-family pytest mutation panel</title>
  <rect width="960" height="408" rx="20" fill="{p['bg0']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <text x="30" y="42" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="11.5" font-weight="700" letter-spacing="1.2">ARCHITECTURE PIPELINE  /  OSTENSIBLE</text>
  <text x="30" y="72" fill="{p['title']}" font-family="{FONT_SANS}" font-size="22" font-weight="750">Can the test actually fail?  <tspan fill="{p['muted']}" font-size="14.5" font-weight="450">Static tautology scan plus isolated scratch mutation runs.</tspan></text>

  <rect x="28" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="46" y="122" width="42" height="26" rx="8" fill="{p['rose_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="67" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">01</text>
  <text x="46" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">CONFIG &amp; SCOPE</text>
  <line x1="46" y1="190" x2="224" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="46" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="46" dy="0">Resolves all 7 pytest 9.1.1</tspan><tspan x="46" dy="19">upward config files, PR</tspan><tspan x="46" dy="19">--changed test files, and</tspan><tspan x="46" dy="19">imported source modules</tspan></text>
  <path d="M245 218 H255 M251 214 L255 218 L251 222" stroke="{p['accent']}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="258" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="276" y="122" width="42" height="26" rx="8" fill="{p['rose_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="297" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">02</text>
  <text x="276" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">STATIC TAUTOLOGY SCAN</text>
  <line x1="276" y1="190" x2="454" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="276" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="276" dy="0">Pure-Rust Python 3.12 AST</tspan><tspan x="276" dy="19">scan flags mock_return_value</tspan><tspan x="276" dy="19">across conftest.py chains,</tspan><tspan x="276" dy="19">self_comparison, constants</tspan></text>
  <path d="M475 218 H485 M481 214 L485 218 L481 222" stroke="{p['accent']}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="488" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="506" y="122" width="42" height="26" rx="8" fill="{p['rose_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="527" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">03</text>
  <text x="506" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">SCRATCH MUTANT PANEL</text>
  <line x1="506" y1="190" x2="684" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="506" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="506" dy="0">Copies tree cleanly, runs</tspan><tspan x="506" dy="19">batched JUnit pytest across</tspan><tspan x="506" dy="19">--jobs workers with strict</tspan><tspan x="506" dy="19">PGID timeout &amp; --budget</tspan></text>
  <path d="M705 218 H715 M711 214 L715 218 L711 222" stroke="{p['accent']}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" fill="none"/>

  <rect x="718" y="104" width="214" height="228" rx="14" fill="{p['surface']}" stroke="{p['stroke']}" stroke-width="1.5"/>
  <rect x="736" y="122" width="42" height="26" rx="8" fill="{p['rose_bg']}" stroke="{p['accent']}" stroke-width="1.2"/>
  <text x="757" y="139.5" text-anchor="middle" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="12" font-weight="700">04</text>
  <text x="736" y="176" fill="{p['title']}" font-family="{FONT_SANS}" font-size="13.5" font-weight="750" letter-spacing="0.4">VERDICTS &amp; PR GATE</text>
  <line x1="736" y1="190" x2="914" y2="190" stroke="{p['stroke']}" stroke-width="1"/>
  <text x="736" y="216" fill="{p['body']}" font-family="{FONT_SANS}" font-size="13"><tspan x="736" dy="0">Names can_fail, baseline_</tspan><tspan x="736" dy="19">failed, inconclusive, and</tspan><tspan x="736" dy="19">decorative_candidate tests;</tspan><tspan x="736" dy="19">--check exits 1 on findings</tspan></text>

  <rect x="28" y="350" width="904" height="38" rx="10" fill="{p['surface2']}" stroke="{p['stroke']}" stroke-width="1"/>
  <circle cx="48" cy="369" r="4.5" fill="{p['green_ink']}"/>
  <text x="62" y="373.5" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="11.5">Linux musl, macOS, Windows  |  Project tree untouched  |  Browser WASM Tautology Lab ready</text>
</svg>
"""


def render_gate_truth_arc_svg(mode: str) -> str:
    p = THEMES[mode]
    cards = [
        ("01", "stillgate", "Did it run?", ["Reconciles required", "checks, workflows,", "and run history"], False),
        ("02", "finaltree", "What did it run on?", ["Verifies the exact", "tree CI evaluated", "vs merged"], False),
        ("03", "blindgate", "What did it read?", ["Diffs strace file", "reads against", "claimed surfaces"], False),
        ("04", "ostensible", "Can the test fail?", ["Scans mock", "tautologies and", "runs 4-family", "mutants"], True),
        ("05", "canaryfield", "Does CI catch bugs?", ["Plants 264 defect", "seeds to score", "gate catch rates"], False),
        ("06", "greenharvest", "Does it earn runtime?", ["Weighs marginal", "catch value per", "second of CI time"], False),
    ]
    blocks = []
    for idx, (num, name, q, lines, active) in enumerate(cards):
        x = 24 + idx * 153
        fill = p["rose_bg"] if active else p["surface"]
        stroke = p["accent"] if active else p["stroke"]
        sw = "2.2" if active else "1.3"
        q_fill = p["accent"] if active else p["title"]
        badge = (
            f'<rect x="{x+12}" y="100" width="68" height="20" rx="10" fill="{p["accent"]}"/>'
            f'<text x="{x+46}" y="113.5" text-anchor="middle" fill="{p["bg0"]}" font-family="{FONT_MONO}" font-size="9.5" font-weight="800">THIS REPO</text>'
            if active
            else f'<text x="{x+12}" y="114" fill="{p["muted"]}" font-family="{FONT_MONO}" font-size="10.5" font-weight="700">{num}</text>'
        )
        tspans = "".join(
            f'<tspan x="{x+12}" dy="{0 if i == 0 else 16}">{ln}</tspan>'
            for i, ln in enumerate(lines)
        )
        blocks.append(
            f'<rect x="{x}" y="88" width="143" height="196" rx="12" fill="{fill}" stroke="{stroke}" stroke-width="{sw}"/>'
            f'{badge}'
            f'<text x="{x+12}" y="144" fill="{p["title"]}" font-family="{FONT_MONO}" font-size="14" font-weight="750">{name}</text>'
            f'<text x="{x+12}" y="168" fill="{q_fill}" font-family="{FONT_SANS}" font-size="12.5" font-weight="700">{q}</text>'
            f'<line x1="{x+12}" y1="180" x2="{x+131}" y2="180" stroke="{p["stroke"]}" stroke-width="1"/>'
            f'<text x="{x+12}" y="202" fill="{p["body"]}" font-family="{FONT_SANS}" font-size="11.5">{tspans}</text>'
        )
    joined = "\n  ".join(blocks)
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 960 310" width="960" height="310" role="img" aria-label="Gate Truth verification suite architecture">
  <title>The Gate Truth verification arc showing where ostensible sits among its siblings</title>
  <rect width="960" height="310" rx="20" fill="{p['bg0']}" stroke="{p['frame']}" stroke-width="1.5"/>
  <text x="26" y="38" fill="{p['accent']}" font-family="{FONT_MONO}" font-size="11.5" font-weight="700" letter-spacing="1.2">THE GATE TRUTH SUITE  /  SIX ORTHOGONAL QUESTIONS</text>
  <text x="26" y="66" fill="{p['title']}" font-family="{FONT_SANS}" font-size="19" font-weight="750">A green merge button is an assumption until every layer of the gate is proven.</text>
  {joined}
</svg>
"""


def render_social_card_svg() -> str:
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1280 640" width="1280" height="640" role="img" aria-label="ostensible social card">
  <title>ostensible {VERSION_TAG} - Convict tests that cannot fail</title>
  <defs>
    <radialGradient id="sc-glow" cx="24%" cy="34%" r="58%">
      <stop offset="0%" stop-color="#2a111a"/>
      <stop offset="55%" stop-color="#111319"/>
      <stop offset="100%" stop-color="#08090c"/>
    </radialGradient>
    <pattern id="sc-dots" width="28" height="28" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1.15" fill="#2a2f3d"/>
    </pattern>
  </defs>
  <rect width="1280" height="640" fill="url(#sc-glow)"/>
  <rect width="1280" height="640" fill="url(#sc-dots)" opacity="0.65"/>

  <text x="58" y="68" fill="#9ca3af" font-family="{FONT_MONO}" font-size="19" font-weight="600">github.com/david-engelmann/ostensible</text>
  <rect x="1116" y="42" width="106" height="36" rx="18" fill="#32101a" stroke="#f43f5e" stroke-width="1.5"/>
  <text x="1169" y="66" text-anchor="middle" fill="#fb7185" font-family="{FONT_MONO}" font-size="16" font-weight="700">{VERSION_TAG}</text>

  <g transform="translate(58, 178)">
    <rect x="0" y="0" width="74" height="74" rx="18" fill="#14161c" stroke="#f43f5e" stroke-width="2.6"/>
    <circle cx="37" cy="37" r="22" fill="#32101a" stroke="#f43f5e" stroke-width="2.8"/>
    <path d="M26 38 L34 46 L49 30" fill="none" stroke="#34d399" stroke-width="3.8" stroke-linecap="round" stroke-linejoin="round"/>
  </g>

  <text x="152" y="236" fill="#f8fafc" font-family="{FONT_SANS}" font-size="68" font-weight="800" letter-spacing="-1.6">ostensible</text>
  <text x="58" y="308" fill="#f8fafc" font-family="{FONT_SANS}" font-size="34" font-weight="750">Can the test actually fail?</text>
  <text x="58" y="350" fill="#f8fafc" font-family="{FONT_SANS}" font-size="34" font-weight="750">Convict decorative suites fast</text>
  <text x="58" y="400" fill="#9ca3af" font-family="{FONT_SANS}" font-size="20">500 PyPI pkgs · 433,493 tests · 99.88% parse parity</text>
  <text x="58" y="429" fill="#9ca3af" font-family="{FONT_SANS}" font-size="20">190 unfalsifiable assertions · 3.53% dynamic survivors.</text>

  <rect x="708" y="182" width="514" height="278" rx="18" fill="#14161c" stroke="#2f3545" stroke-width="1.6"/>
  <rect x="728" y="204" width="474" height="52" rx="10" fill="#0b291d" stroke="#34d399" stroke-width="1.4"/>
  <text x="748" y="236" fill="#e5e7eb" font-family="{FONT_MONO}" font-size="16">test_calc.py</text>
  <text x="1182" y="236" text-anchor="end" fill="#34d399" font-family="{FONT_MONO}" font-size="16" font-weight="750">CAN_FAIL · 9/9 RED</text>

  <rect x="728" y="268" width="474" height="52" rx="10" fill="#321318" stroke="#f87171" stroke-width="1.4"/>
  <text x="748" y="300" fill="#e5e7eb" font-family="{FONT_MONO}" font-size="16">test_greeter.py</text>
  <text x="1182" y="300" text-anchor="end" fill="#f87171" font-family="{FONT_MONO}" font-size="16" font-weight="750">DECORATIVE_CANDIDATE</text>

  <rect x="728" y="332" width="474" height="52" rx="10" fill="#2a1f08" stroke="#f59e0b" stroke-width="1.4"/>
  <text x="748" y="364" fill="#e5e7eb" font-family="{FONT_MONO}" font-size="16">mock_return_value · line 8</text>
  <text x="1182" y="364" text-anchor="end" fill="#fbbf24" font-family="{FONT_MONO}" font-size="16" font-weight="750">42 == 42</text>

  <rect x="728" y="396" width="474" height="46" rx="10" fill="#0d2538" stroke="#38bdf8" stroke-width="1.4"/>
  <text x="748" y="424" fill="#7dd3fc" font-family="{FONT_MONO}" font-size="15.5" font-weight="700">--check -&gt; EXIT 1</text>
  <text x="1182" y="424" text-anchor="end" fill="#cbd5e1" font-family="{FONT_MONO}" font-size="15">ostensible-report/3</text>

  <rect x="58" y="532" width="188" height="44" rx="22" fill="#32101a" stroke="#f43f5e" stroke-width="1.4"/>
  <text x="152" y="560" text-anchor="middle" fill="#fb7185" font-family="{FONT_MONO}" font-size="15" font-weight="700">--static-only</text>

  <rect x="262" y="532" width="188" height="44" rx="22" fill="#14161c" stroke="#33394a" stroke-width="1.3"/>
  <text x="356" y="560" text-anchor="middle" fill="#e5e7eb" font-family="{FONT_MONO}" font-size="15" font-weight="600">SARIF 2.1.0</text>

  <rect x="466" y="532" width="194" height="44" rx="22" fill="#14161c" stroke="#33394a" stroke-width="1.3"/>
  <text x="563" y="560" text-anchor="middle" fill="#e5e7eb" font-family="{FONT_MONO}" font-size="15" font-weight="600">WASM Tautology Lab</text>

  <rect x="676" y="532" width="184" height="44" rx="22" fill="#14161c" stroke="#33394a" stroke-width="1.3"/>
  <text x="768" y="560" text-anchor="middle" fill="#e5e7eb" font-family="{FONT_MONO}" font-size="15" font-weight="600">GitHub Action</text>

  <rect x="876" y="532" width="236" height="44" rx="22" fill="#14161c" stroke="#33394a" stroke-width="1.3"/>
  <text x="994" y="560" text-anchor="middle" fill="#e5e7eb" font-family="{FONT_MONO}" font-size="15" font-weight="600">PR --changed &amp; --budget</text>
</svg>
"""


def render_profile_card_svg(mode: str, compact: bool = False) -> str:
    """Responsive GitHub profile card matching david-engelmann/README.md card dimensions."""
    p = THEMES[mode]
    w, h = (360, 276) if compact else (423, 262)
    pad = 16 if compact else 20
    inner = w - pad * 2
    title_text = (
        "ostensible. 500 popular PyPI packages audited with zero Python executed. "
        "433,493 test functions scanned in 143.5 seconds at 99.88% CPython 3.12 parse parity. "
        "190 non-reflexivity unfalsifiable assertions across 43 packages and 800 self-comparisons. "
        "27 of 765 dynamic test functions (3.53%) stayed green under every applicable mutant across 23 pure-Python packages."
    )
    rows = [
        ("STATIC  500 PyPI pkgs", "433,493 tests", p["blue_bg"], p["blue_ink"]),
        ("UNFALSIFIABLE  4 rules", "190 in 43 pkgs", p["amber_bg"], p["amber_ink"]),
        ("DIRECT BUGS  mock/tuple/lit", "49 in 21 pkgs", p["red_bg"], p["red_ink"]),
        ("DYNAMIC  23 pkgs · pytest", "27/765 (3.53%)", p["rose_bg"], p["rose_ink"]),
    ]
    row_svg = []
    y0 = 104 if compact else 98
    rh = 31 if compact else 29
    gap = 6
    fs_row = 10.5 if compact else 11.2
    for idx, (left, right, bg, ink) in enumerate(rows):
        y = y0 + idx * (rh + gap)
        row_svg.append(
            f'<rect x="{pad}" y="{y}" width="{inner}" height="{rh}" rx="7" fill="{bg}" stroke="{ink}" stroke-opacity="0.45" stroke-width="1"/>'
            f'<text x="{pad + 10}" y="{y + rh - 10}" fill="{p["head"]}" font-family="{FONT_MONO}" font-size="{fs_row}" font-weight="600">{left}</text>'
            f'<text x="{w - pad - 10}" y="{y + rh - 10}" text-anchor="end" fill="{ink}" font-family="{FONT_MONO}" font-size="{fs_row}" font-weight="750">{right}</text>'
        )
    footer_y = h - 18
    footer_left = "99.88% CPython 3.12 parity" if compact else "99.88% CPython 3.12 parity · 800 self-comparisons separate"
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}" role="img">
  <title>{title_text}</title>
  <rect x="0.5" y="0.5" width="{w - 1}" height="{h - 1}" rx="15" fill="{p['bg0']}" stroke="{p['frame']}" stroke-width="1"/>
  <path d="M19 0.5H{w - 19}" stroke="{p['accent']}" stroke-width="1.5" stroke-opacity="0.7"/>
  <g transform="translate({pad}, {16 if compact else 14})">
    <rect x="0" y="0" width="24" height="24" rx="6" fill="{p['surface']}" stroke="{p['accent']}" stroke-width="1.6"/>
    <circle cx="12" cy="12" r="7" fill="{p['rose_bg']}" stroke="{p['accent']}" stroke-width="1.4"/>
    <path d="M8.5 12.2 L11 14.7 L15.5 9.5" fill="none" stroke="{p['green_ink']}" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"/>
    <text x="33" y="17" fill="{p['title']}" font-family="{FONT_SANS}" font-size="16" font-weight="750" letter-spacing="-0.3">ostensible</text>
    <rect x="{inner - 64}" y="2" width="64" height="20" rx="10" fill="{p['rose_bg']}" stroke="{p['accent']}" stroke-width="1"/>
    <text x="{inner - 32}" y="15.5" text-anchor="middle" fill="{p['rose_ink']}" font-family="{FONT_MONO}" font-size="10" font-weight="700">{VERSION_TAG}</text>
  </g>
  <text x="{pad}" y="{64 if compact else 60}" fill="{p['title']}" font-family="{FONT_SANS}" font-size="{13.5 if compact else 14.2}" font-weight="700">How many tests in 500 Python packages</text>
  <text x="{pad}" y="{82 if compact else 78}" fill="{p['accent']}" font-family="{FONT_SANS}" font-size="{13.5 if compact else 14.2}" font-weight="700">can never fail? <tspan fill="{p['muted']}" font-weight="500" font-size="11.5">Zero-Python static + pytest.</tspan></text>
  {"".join(row_svg)}
  <text x="{pad}" y="{footer_y}" fill="{p['muted']}" font-family="{FONT_MONO}" font-size="9.8">{footer_left}</text>
  <text x="{w - pad}" y="{footer_y}" text-anchor="end" fill="{p['green_ink']}" font-family="{FONT_MONO}" font-size="9.8" font-weight="700">143.5s</text>
</svg>
"""


def png_dimensions(path: Path) -> tuple[int, int]:
    data = path.read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n", f"{path} is not a valid PNG"
    width, height = struct.unpack(">II", data[16:24])
    return width, height


def chrome_render_svg_to_png(svg_path: Path, png_path: Path, width: int, height: int) -> None:
    chrome = Path("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
    if not chrome.exists():
        raise FileNotFoundError("Google Chrome not found for PNG rendering")
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        tmp = Path(tmpdir)
        html = tmp / "render.html"
        svg_uri = svg_path.resolve().as_uri()
        html.write_text(
            f"""<!DOCTYPE html><html><body style="margin:0;padding:0;overflow:hidden;background:transparent;">
<img src="{svg_uri}" style="display:block;width:{width}px;height:{height}px;">
</body></html>""",
            encoding="utf-8",
        )
        temp_png = tmp / "render.png"
        proc = subprocess.run(
            [
                str(chrome),
                "--headless=new",
                "--disable-gpu",
                "--no-sandbox",
                "--hide-scrollbars",
                f"--user-data-dir={tmp / 'chrome-profile'}",
                "--default-background-color=00000000",
                f"--window-size={width},{height}",
                f"--screenshot={temp_png}",
                html.resolve().as_uri(),
            ],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        if not (temp_png.is_file() and temp_png.stat().st_size > 100):
            raise RuntimeError(f"Chrome failed with rc={proc.returncode} and wrote no valid PNG")
        got_w, got_h = png_dimensions(temp_png)
        assert (got_w, got_h) == (width, height), f"expected {width}x{height}, got {got_w}x{got_h}"
        shutil.move(str(temp_png), str(png_path))


def resolve_pytest_executable() -> str:
    candidates: list[str] = []
    if os.environ.get("OSTENSIBLE_PYTHON"):
        candidates.append(os.environ["OSTENSIBLE_PYTHON"])
    for name in ("python3", "python"):
        found = shutil.which(name)
        if found:
            candidates.append(found)
    for raw in candidates:
        if not raw:
            continue
        py = Path(raw)
        if not py.exists():
            continue
        probe = subprocess.run(
            [str(py), "-c", "import pytest, sys; print(sys.executable)"],
            text=True,
            capture_output=True,
        )
        if probe.returncode == 0:
            real_py = probe.stdout.strip()
            return real_py if real_py else str(py)
    raise RuntimeError("No python interpreter with pytest installed was found (set OSTENSIBLE_PYTHON)")


def build_real_demo_cast(binary: Path, scratch: Path) -> Path:
    """Run real ostensible commands against examples/demo_project and examples/agent_written."""
    py_exe = resolve_pytest_executable()
    run_env = os.environ.copy()

    def run_cli(args: list[str]) -> tuple[int, str]:
        proc = subprocess.run(
            [str(binary), *args],
            text=True,
            capture_output=True,
            cwd=REPO_ROOT,
            env=run_env,
        )
        return proc.returncode, (proc.stdout or proc.stderr).rstrip()

    ver_rc, ver_out = run_cli(["--version"])
    assert ver_rc == 0 and ver_out == f"ostensible {VERSION}", (
        f"stale or mismatched release binary: rc={ver_rc} out={ver_out!r}"
    )

    static_rc, static_out = run_cli(["--static-only", "examples/demo_project"])
    assert static_rc == 0, f"expected 0 exit from --static-only, got {static_rc}"
    assert "mode - static only" in static_out

    demo_rc, demo_out = run_cli(["--python", py_exe, "--jobs", "4", "examples/demo_project"])
    assert demo_rc == 0, f"expected 0 exit from demo_project, got {demo_rc}"
    assert "test_calc.py - can_fail" in demo_out
    assert "test_greeter.py - decorative_candidate" in demo_out

    chk_rc, chk_out = run_cli(["--python", py_exe, "--check", "--jobs", "4", "examples/agent_written"])
    assert chk_rc == 1, f"expected --check exit 1 on agent_written, got {chk_rc}"
    assert "mock_return_value" in chk_out
    assert "self_comparison" in chk_out
    assert "constant_assert" in chk_out

    events: list[list[object]] = []
    t = 0.0

    def emit(text: str, dt: float = 0.04) -> None:
        nonlocal t
        t += dt
        events.append([round(t, 3), "o", text])

    def type_cmd(cmd: str) -> None:
        emit("\x1b[1;35m$ \x1b[0m", 0.15)
        for ch in cmd:
            emit(ch, 0.022)
        emit("\r\n", 0.20)

    def colorize(line: str) -> str:
        if line.startswith("ostensible report") or line.startswith("project - ") or line.startswith("schema - "):
            return f"\x1b[1;37m{line}\x1b[0m"
        if line in ("static findings", "test file verdicts"):
            return f"\x1b[1;36m{line}\x1b[0m"
        if "mock_return_value" in line or "self_comparison" in line or "constant_assert" in line:
            return f"\x1b[33m{line}\x1b[0m"
        if " - can_fail" in line or "turned red under" in line:
            return f"\x1b[1;32m{line}\x1b[0m"
        if "decorative_candidate" in line or "decorative candidate" in line:
            return f"\x1b[1;31m{line}\x1b[0m"
        if "mutant that walked through" in line:
            return f"\x1b[35m{line}\x1b[0m"
        return line

    emit(f"\x1b[1;35m# ostensible {VERSION_TAG} - 500 PyPI pkgs audited, zero Python static scan + 4-family mutation\x1b[0m\r\n", 0.25)
    type_cmd("ostensible --static-only examples/demo_project")
    for ln in static_out.splitlines()[:8]:
        emit(colorize(ln) + "\r\n", 0.05)
    emit("\r\n", 0.9)

    type_cmd("ostensible --jobs 4 examples/demo_project")

    demo_lines = demo_out.splitlines()
    for ln in demo_lines[:7]:
        emit(colorize(ln) + "\r\n", 0.05)
    emit("\x1b[90m  ... (test_calc.py turned red under 9 of 9 mutants)\x1b[0m\r\n", 0.08)
    for ln in demo_lines[-7:]:
        emit(colorize(ln) + "\r\n", 0.07)
    emit("\r\n", 1.1)

    type_cmd("ostensible --check --jobs 4 examples/agent_written")
    for ln in chk_out.splitlines()[:10]:
        emit(colorize(ln) + "\r\n", 0.06)
    emit(f"\x1b[1;31mexit {chk_rc}\x1b[0m  \x1b[33m# convicted 3 static tautologies + decorative_candidate\x1b[0m\r\n", 2.0)

    cast_path = scratch / "money-shot.cast"
    header = json.dumps({"version": 2, "width": 128, "height": 36, "title": f"ostensible {VERSION_TAG}"})
    cast_lines = [header, *(json.dumps(ev) for ev in events)]
    cast_path.write_text("\n".join(cast_lines) + "\n", encoding="utf-8")
    return cast_path


def render_demo_gif_and_poster() -> None:
    agg = shutil.which("agg") or "/opt/homebrew/bin/agg"
    ffmpeg = shutil.which("ffmpeg") or "/opt/homebrew/bin/ffmpeg"
    binary = REPO_ROOT / "target" / "release" / "ostensible"
    assert binary.is_file(), f"build release binary first at {binary}"
    with tempfile.TemporaryDirectory(dir=REPO_ROOT) as tmpdir:
        scratch = Path(tmpdir)
        cast_path = build_real_demo_cast(binary, scratch)
        scratch_gif = scratch / "money-shot.gif"
        scratch_poster = scratch / "money-shot-poster.png"
        subprocess.run(
            [
                agg,
                "--theme",
                "monokai",
                "--font-size",
                "16",
                "--cols",
                "128",
                "--rows",
                "36",
                str(cast_path),
                str(scratch_gif),
            ],
            check=True,
        )
        frames_dir = scratch / "frames"
        frames_dir.mkdir(parents=True, exist_ok=True)
        subprocess.run(
            [
                ffmpeg,
                "-y",
                "-i",
                str(scratch_gif),
                str(frames_dir / "frame_%04d.png"),
            ],
            check=True,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        all_frames = sorted(frames_dir.glob("frame_*.png"))
        assert all_frames, "ffmpeg extracted zero frames from money-shot.gif"
        mid_idx = max(0, int(len(all_frames) * 0.94))
        shutil.copyfile(all_frames[mid_idx], scratch_poster)
        assert scratch_gif.stat().st_size < 2_500_000, f"money-shot.gif too large: {scratch_gif.stat().st_size}"
        png_dimensions(scratch_poster)
        shutil.copyfile(scratch_gif, DOCS_MEDIA / "money-shot.gif")
        shutil.copyfile(scratch_poster, DOCS_MEDIA / "money-shot-poster.png")


def generated_svgs() -> dict[Path, str]:
    out: dict[Path, str] = {
        DOCS_MEDIA / "icon.svg": render_icon_svg(),
        DOCS_MEDIA / "social-card.svg": render_social_card_svg(),
    }
    for mode in ("dark", "light"):
        out[DOCS_MEDIA / f"ostensible-lockup-{mode}.svg"] = render_lockup_svg(mode)
        out[DOCS_MEDIA / f"hero-{mode}.svg"] = render_hero_svg(mode)
        out[DOCS_MEDIA / f"how-it-works-{mode}.svg"] = render_how_it_works_svg(mode)
        out[DOCS_MEDIA / f"gate-truth-arc-{mode}.svg"] = render_gate_truth_arc_svg(mode)
        out[DOCS_MEDIA / f"profile-card-{mode}.svg"] = render_profile_card_svg(mode, compact=False)
        out[DOCS_MEDIA / f"profile-card-s-{mode}.svg"] = render_profile_card_svg(mode, compact=True)
    return out


def validate_svg_file(path: Path) -> None:
    ET.fromstring(path.read_text(encoding="utf-8"))


def main() -> int:
    parser = argparse.ArgumentParser(description="Render deterministic ostensible brand visuals and money shot")
    parser.add_argument("--skip-gif", action="store_true", help="Only render SVGs and PNGs")
    args = parser.parse_args()

    DOCS_MEDIA.mkdir(parents=True, exist_ok=True)
    for path, content in generated_svgs().items():
        path.write_text(content, encoding="utf-8")
        validate_svg_file(path)

    chrome_render_svg_to_png(DOCS_MEDIA / "icon.svg", DOCS_MEDIA / "icon.png", 512, 512)
    chrome_render_svg_to_png(DOCS_MEDIA / "social-card.svg", DOCS_MEDIA / "social-card.png", 1280, 640)

    if not args.skip_gif:
        render_demo_gif_and_poster()

    print(f"Rendered ostensible {VERSION_TAG} assets in {DOCS_MEDIA}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
