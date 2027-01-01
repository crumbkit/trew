//! Self-contained single-file HTML renderer for `trew matrix --html`.
//!
//! Styled with Flightdeck's OKLCH `light-dark()` token palette and zero
//! external assets so the output can be opened directly or shared via `flare`.

use std::fmt::Write as _;

use trew::{MatrixReport, Verdict};

/// Renders `report` into a standalone HTML5 document with inline CSS and a
/// small vanilla JS filter/inspector.
pub(crate) fn render_matrix_html(report: &MatrixReport) -> String {
    let title = report.standards.as_deref().unwrap_or("Standards Matrix");
    let total_pass: usize = report.repos.iter().map(|r| r.passed).sum();
    let total_fail: usize = report.repos.iter().map(|r| r.failed).sum();
    let total_waived: usize = report.repos.iter().map(|r| r.waived).sum();
    let total_applicable = total_pass + total_fail + total_waived;
    let pct = ((total_pass + total_waived) * 100)
        .checked_div(total_applicable)
        .unwrap_or(100);

    let mut out = String::with_capacity(16 * 1024);
    let _ = write!(
        out,
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>{title_esc} — trew matrix</title>
<style>
:root {{
  color-scheme: light dark;
  --radius: 0.25rem;
  --sans: "IBM Plex Sans", -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif;
  --mono: "JetBrains Mono", ui-monospace, "SF Mono", Menlo, Consolas, monospace;
  --bg: light-dark(oklch(97% 0.005 240), oklch(14% 0.01 240));
  --fg: light-dark(oklch(18% 0.015 240), oklch(93% 0.006 240));
  --card: light-dark(oklch(99.5% 0.002 240), oklch(17% 0.01 240));
  --muted: light-dark(oklch(94% 0.006 240), oklch(20% 0.01 240));
  --muted-fg: light-dark(oklch(42% 0.015 240), oklch(74% 0.01 240));
  --faint-fg: light-dark(oklch(50% 0.015 240), oklch(60% 0.012 240));
  --border: light-dark(oklch(86% 0.01 240), oklch(28% 0.012 240));
  --primary: light-dark(oklch(46% 0.15 230), oklch(78% 0.13 225));
  --ok: light-dark(oklch(45% 0.13 150), oklch(78% 0.14 150));
  --ok-soft: light-dark(oklch(93% 0.05 150), oklch(24% 0.05 150));
  --warn: light-dark(oklch(50% 0.13 75), oklch(82% 0.14 80));
  --warn-soft: light-dark(oklch(94% 0.07 85), oklch(26% 0.06 80));
  --fail: light-dark(oklch(50% 0.2 27), oklch(74% 0.17 25));
  --fail-soft: light-dark(oklch(94% 0.04 27), oklch(25% 0.07 25));
}}
:root[data-theme="light"] {{ color-scheme: light; }}
:root[data-theme="dark"] {{ color-scheme: dark; }}
* {{ box-sizing: border-box; }}
body {{
  margin: 0;
  padding: 20px 24px 36px;
  font-family: var(--sans);
  font-size: 13px;
  line-height: 1.45;
  background: var(--bg);
  color: var(--fg);
}}
.wrap {{ max-width: 1280px; margin: 0 auto; }}
header {{
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 14px;
}}
h1 {{
  margin: 0;
  font-size: 17px;
  font-weight: 600;
  letter-spacing: -0.01em;
}}
.sub {{ color: var(--muted-fg); font-size: 12px; margin-left: 8px; font-family: var(--mono); }}
.controls {{
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
}}
.stats {{
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-bottom: 12px;
}}
.stat {{
  background: var(--card);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 6px 10px;
  display: inline-flex;
  align-items: baseline;
  gap: 6px;
}}
.stat b {{ font-family: var(--mono); font-size: 14px; font-weight: 600; }}
.stat span {{ color: var(--muted-fg); font-size: 11px; text-transform: uppercase; letter-spacing: 0.04em; }}
.stat.ok b {{ color: var(--ok); }}
.stat.fail b {{ color: var(--fail); }}
.stat.warn b {{ color: var(--warn); }}
button, input[type="search"] {{
  font: inherit;
  font-size: 12px;
  color: var(--fg);
  background: var(--card);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 4px 9px;
}}
button {{ cursor: pointer; }}
button:hover {{ border-color: var(--primary); }}
button[aria-pressed="true"] {{
  border-color: var(--primary);
  color: var(--primary);
  font-weight: 600;
}}
input[type="search"] {{ min-width: 180px; }}
.table-wrap {{
  overflow-x: auto;
  background: var(--card);
  border: 1px solid var(--border);
  border-radius: var(--radius);
}}
table {{
  width: 100%;
  border-collapse: collapse;
  font-size: 12px;
}}
th, td {{
  padding: 5px 5px;
  border-bottom: 1px solid var(--border);
  text-align: center;
  white-space: nowrap;
}}
thead th {{
  background: var(--muted);
  color: var(--muted-fg);
  font-family: var(--mono);
  font-size: 10.5px;
  font-weight: 600;
  position: sticky;
  top: 0;
  z-index: 1;
}}
th.repo, td.repo {{
  text-align: left;
  padding-left: 8px;
  padding-right: 8px;
  font-family: var(--mono);
  font-weight: 600;
  position: sticky;
  left: 0;
  background: var(--card);
  border-right: 1px solid var(--border);
  z-index: 2;
}}
thead th.repo, tfoot td.repo {{ background: var(--muted); z-index: 3; }}
tfoot td {{
  background: var(--muted);
  color: var(--muted-fg);
  font-family: var(--mono);
  font-size: 11px;
  border-bottom: none;
}}
td.score {{ font-family: var(--mono); color: var(--muted-fg); border-left: 1px solid var(--border); }}
.cell-btn {{
  border: none;
  background: transparent;
  padding: 0;
  width: 100%;
  font: inherit;
}}
.badge {{
  display: inline-block;
  min-width: 24px;
  padding: 1px 5px;
  border-radius: var(--radius);
  font-family: var(--mono);
  font-size: 11px;
  font-weight: 600;
}}
.v-pass {{ background: var(--ok-soft); color: var(--ok); }}
.v-fail {{ background: var(--fail-soft); color: var(--fail); }}
.v-waived {{ background: var(--warn-soft); color: var(--warn); }}
.v-na {{ color: var(--faint-fg); }}
.selected {{ outline: 2px solid var(--primary); outline-offset: -2px; }}
.inspector {{
  margin-top: 10px;
  padding: 10px 12px;
  background: var(--card);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  display: none;
  gap: 10px;
  align-items: baseline;
  flex-wrap: wrap;
}}
.inspector.open {{ display: flex; }}
.inspector code {{ font-family: var(--mono); font-size: 12px; }}
h2 {{
  margin: 20px 0 8px;
  font-size: 13px;
  font-weight: 600;
  color: var(--muted-fg);
  text-transform: uppercase;
  letter-spacing: 0.04em;
}}
.drift td {{ text-align: left; white-space: normal; }}
.drift td.mono {{ font-family: var(--mono); white-space: nowrap; }}
.empty {{ padding: 14px; color: var(--muted-fg); text-align: center; }}
.hidden {{ display: none !important; }}
</style>
</head>
<body>
<div class="wrap">
<header>
  <div><h1>{title_esc}</h1><span class="sub">trew matrix</span></div>
  <div class="controls">
    <button type="button" data-filter="all" aria-pressed="true">All</button>
    <button type="button" data-filter="fail" aria-pressed="false">Failing</button>
    <button type="button" data-filter="waived" aria-pressed="false">Waived</button>
    <input id="q" type="search" placeholder="Filter repos or facts..." aria-label="Filter repos or facts">
    <button id="theme" type="button" title="Cycle theme">Theme: auto</button>
  </div>
</header>
<div class="stats">
  <div class="stat"><b>{repo_count}</b><span>Repos</span></div>
  <div class="stat"><b>{pct}%</b><span>Passing</span></div>
  <div class="stat ok"><b>{total_pass}</b><span>Pass</span></div>
  <div class="stat fail"><b>{total_fail}</b><span>Fail</span></div>
  <div class="stat warn"><b>{total_waived}</b><span>Waived</span></div>
</div>
<div class="table-wrap">
<table id="matrix">
<thead><tr><th class="repo">REPO</th>"#,
        title_esc = escape_html(title),
        repo_count = report.repos.len(),
    );

    for (idx, label) in report.fact_labels.iter().enumerate() {
        let id = report.fact_ids.get(idx).map_or("", String::as_str);
        let desc = report.fact_descriptions.get(idx).map_or("", String::as_str);
        let tip = if desc.is_empty() {
            id.to_owned()
        } else {
            format!("{id}: {desc}")
        };
        let _ = write!(
            out,
            r#"<th title="{}">{}</th>"#,
            escape_html(&tip),
            escape_html(label)
        );
    }
    out.push_str(r#"<th class="score">SCORE</th></tr></thead><tbody>"#);

    for (r_idx, repo) in report.repos.iter().enumerate() {
        let applicable = repo.passed + repo.failed + repo.waived;
        let has_fail = if repo.failed > 0 { "1" } else { "0" };
        let has_waived = if repo.waived > 0 { "1" } else { "0" };
        let _ = write!(
            out,
            r#"<tr data-repo="{}" data-fail="{has_fail}" data-waived="{has_waived}"><td class="repo">{}</td>"#,
            escape_html(&repo.repo.to_lowercase()),
            escape_html(&repo.repo),
        );
        for (f_idx, fact) in repo.facts.iter().enumerate() {
            let (cls, sym) = match fact.verdict {
                Verdict::Pass => ("v-pass", "ok"),
                Verdict::Fail => ("v-fail", "NO"),
                Verdict::Waived => ("v-waived", "~"),
                Verdict::NotApplicable => ("v-na", "·"),
            };
            let tip = match &fact.detail {
                Some(d) => format!("{} — {} ({d})", fact.id, fact.observed),
                None => format!("{} — {}", fact.id, fact.observed),
            };
            let _ = write!(
                out,
                r#"<td data-r="{r_idx}" data-f="{f_idx}"><button type="button" class="cell-btn" title="{}"><span class="badge {cls}">{sym}</span></button></td>"#,
                escape_html(&tip),
            );
        }
        let _ = write!(
            out,
            r#"<td class="score">{}/{applicable}</td></tr>"#,
            repo.passed + repo.waived
        );
    }

    out.push_str(r#"</tbody><tfoot><tr><td class="repo">PASS / APPL</td>"#);
    for col in 0..report.fact_ids.len() {
        let mut ok = 0usize;
        let mut appl = 0usize;
        for repo in &report.repos {
            if let Some(f) = repo.facts.get(col) {
                match f.verdict {
                    Verdict::Pass | Verdict::Waived => {
                        ok += 1;
                        appl += 1;
                    }
                    Verdict::Fail => appl += 1,
                    Verdict::NotApplicable => {}
                }
            }
        }
        let _ = write!(out, "<td>{ok}/{appl}</td>");
    }
    let _ = write!(
        out,
        r#"<td class="score">{}/{total_applicable}</td></tr></tfoot></table></div>
<div id="inspector" class="inspector" aria-live="polite"></div>
<h2>Drift &amp; Waivers</h2>
<div class="table-wrap">
<table class="drift" id="drift">
<thead><tr><th>STATUS</th><th>REPO</th><th>FACT</th><th>OBSERVED</th><th>DETAIL</th></tr></thead>
<tbody>"#,
        total_pass + total_waived,
    );

    let mut drift_count = 0usize;
    for repo in &report.repos {
        for fact in &repo.facts {
            if !matches!(fact.verdict, Verdict::Fail | Verdict::Waived) {
                continue;
            }
            drift_count += 1;
            let (cls, tag, kind) = if fact.verdict == Verdict::Fail {
                ("v-fail", "FAIL", "fail")
            } else {
                ("v-waived", "WAIV", "waived")
            };
            let detail = fact.detail.as_deref().unwrap_or("");
            let search =
                format!("{} {} {} {}", repo.repo, fact.id, fact.observed, detail).to_lowercase();
            let _ = write!(
                out,
                r#"<tr data-kind="{kind}" data-search="{}"><td><span class="badge {cls}">{tag}</span></td><td class="mono">{}</td><td class="mono">{}</td><td class="mono">{}</td><td>{}</td></tr>"#,
                escape_html(&search),
                escape_html(&repo.repo),
                escape_html(&fact.id),
                escape_html(&fact.observed),
                escape_html(detail),
            );
        }
    }
    if drift_count == 0 {
        out.push_str(
            r#"<tr><td colspan="5" class="empty">All applicable facts passed with zero drift.</td></tr>"#,
        );
    }

    let json = serde_json::to_string(report).unwrap_or_else(|_| "{}".to_owned());
    let safe_json = escape_script_json(&json);
    let _ = write!(
        out,
        r##"</tbody></table></div>
</div>
<script id="trew-data" type="application/json">{safe_json}</script>
<script>
(() => {{
  const data = JSON.parse(document.getElementById("trew-data").textContent);
  const rows = [...document.querySelectorAll("#matrix tbody tr")];
  const driftRows = [...document.querySelectorAll("#drift tbody tr[data-kind]")];
  const filterBtns = [...document.querySelectorAll("button[data-filter]")];
  const q = document.getElementById("q");
  const inspector = document.getElementById("inspector");
  let mode = "all";
  let selectedCell = null;

  function apply() {{
    const term = q.value.trim().toLowerCase();
    for (const tr of rows) {{
      const matchMode = mode === "all" || (mode === "fail" && tr.dataset.fail === "1") || (mode === "waived" && tr.dataset.waived === "1");
      const matchText = !term || tr.dataset.repo.includes(term);
      tr.classList.toggle("hidden", !(matchMode && matchText));
    }}
    for (const tr of driftRows) {{
      const matchMode = mode === "all" || tr.dataset.kind === mode;
      const matchText = !term || tr.dataset.search.includes(term);
      tr.classList.toggle("hidden", !(matchMode && matchText));
    }}
  }}

  for (const btn of filterBtns) {{
    btn.addEventListener("click", () => {{
      mode = btn.dataset.filter;
      for (const b of filterBtns) b.setAttribute("aria-pressed", String(b === btn));
      apply();
    }});
  }}
  q.addEventListener("input", apply);

  document.querySelector("#matrix tbody").addEventListener("click", (ev) => {{
    const td = ev.target.closest("td[data-r]");
    if (!td) return;
    if (selectedCell) selectedCell.classList.remove("selected");
    selectedCell = td;
    td.classList.add("selected");
    const r = data.repos[Number(td.dataset.r)];
    const f = r.facts[Number(td.dataset.f)];
    const desc = data.fact_descriptions[Number(td.dataset.f)] || "";
    inspector.replaceChildren();
    const parts = [
      ["code", r.repo],
      ["code", f.id],
      ["span", f.verdict.toUpperCase()],
      ["code", f.observed],
    ];
    for (const [tag, text] of parts) {{
      const el = document.createElement(tag);
      el.textContent = text;
      inspector.appendChild(el);
    }}
    if (f.detail || desc) {{
      const el = document.createElement("span");
      el.style.color = "var(--muted-fg)";
      el.textContent = f.detail || desc;
      inspector.appendChild(el);
    }}
    inspector.classList.add("open");
  }});

  const themeBtn = document.getElementById("theme");
  const themes = ["auto", "dark", "light"];
  let ti = 0;
  themeBtn.addEventListener("click", () => {{
    ti = (ti + 1) % themes.length;
    const t = themes[ti];
    if (t === "auto") document.documentElement.removeAttribute("data-theme");
    else document.documentElement.setAttribute("data-theme", t);
    themeBtn.textContent = "Theme: " + t;
  }});
}})();
</script>
</body>
</html>"##
    );
    out
}

fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

fn escape_script_json(json: &str) -> String {
    json.replace('<', "\\u003c")
        .replace('>', "\\u003e")
        .replace('&', "\\u0026")
        .replace('\u{2028}', "\\u2028")
        .replace('\u{2029}', "\\u2029")
}

#[cfg(test)]
mod tests {
    use trew::{FactResult, MatrixReport, RepoReport, Verdict};

    use super::render_matrix_html;

    #[test]
    fn renders_self_contained_html_and_escapes_untrusted_text() {
        let report = MatrixReport {
            standards: Some("demo<script>".to_owned()),
            fact_ids: vec!["rust/no-unsafe".to_owned()],
            fact_labels: vec!["unsafe".to_owned()],
            fact_descriptions: vec!["Forbids unsafe".to_owned()],
            repos: vec![RepoReport {
                repo: "alpha".to_owned(),
                passed: 0,
                failed: 1,
                waived: 0,
                not_applicable: 0,
                facts: vec![FactResult {
                    id: "rust/no-unsafe".to_owned(),
                    label: "unsafe".to_owned(),
                    verdict: Verdict::Fail,
                    observed: "</script><img onerror=alert(1)>".to_owned(),
                    detail: Some("expected forbid".to_owned()),
                }],
            }],
        };

        let html = render_matrix_html(&report);
        assert!(html.starts_with("<!doctype html>"));
        assert!(html.contains("demo&lt;script&gt;"));
        assert!(!html.contains("</script><img"));
        assert!(html.contains("\\u003c/script\\u003e"));
        assert!(html.len() < 20 * 1024);
    }
}
