import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page } from "@playwright/test";
import type { Result } from "axe-core";

import { addresses, openPreview } from "./preview";

// Existing findings on afb9045, identified on d7a0612 across all three engines.
// Each selector must identify exactly one node within its Example. Positions
// refer only to the Registry's ordered Axis values (ADR-0027).
type NodeIdentity = string | { selector: string; text: string };
type Findings = Record<string, Record<string, NodeIdentity[]>>;

function variants(axis: string, positions: number[], part = "") {
  return positions.map(n => `[data-axis="${axis}"] > :nth-child(${n} of :not([aria-hidden=true]))${part}`);
}

const may31 = 'button[data-month=last][aria-label$="May 31, 2026"]';
const june = (day: number) => `button[aria-label$="June ${day}, 2026"]`;
const segments = (root: string) => ["year", "month", "day"].map(unit => `${root} [aria-label=${unit}]`);
const sides = variants("side", [1, 2, 3, 4]);
const alignments = variants("align", [1, 2, 3]);
const sizes = [1, 2, 3, 4, 5];
const archive = (root: string) => ({ selector: `${root} [role=option][data-disabled=true]`.trim(), text: "Archive" });
const lists = (roots: string[]) => roots.map(root => `${root} [role=listbox]`);
const titles = (roots: string[]) => roots.flatMap(root =>
  ["Citrus", "Berries"].map(text => ({ selector: `${root} .menu-title > div`.trim(), text })));
const tabs = (prefix: string) => ["Overview", "Cost"].map(name => ({ selector: "[role=tab]", text: `${prefix} ${name}` }));

const known: Record<string, Findings> = {
  alert: { "color-contrast": { overview: [".alert-success"], appearance: [".alert-info.alert-soft"] } },
  calendar: { "color-contrast": {
    overview: [may31], dates: [may31], range: [`#range-fixed ${may31}`, `#range-live ${may31}`],
    days: [...variants("day-size", sizes, ` ${may31}`), ...variants("day-appearance", [1], ` ${may31}`)],
    appearance: variants("appearance", [1], ` ${may31}`),
    layout: ["view", "navigation", "title", "grid"].flatMap(part => variants(`${part}-appearance`, [1, 2], ` ${may31}`)),
    months: [may31, ...[28, 29, 30].map(day => `${june(day)}[data-month=last]`)],
    states: [`#disabled ${may31}`, `#unavailable ${may31}`,
      ...[17, 18, 19, 20, 21].map(day => `#unavailable ${june(day)}[data-unavailable=true]`)],
    controlled: [`#controlled ${may31}`],
  } },
  chat: { "color-contrast": { colors: [".chat-bubble-secondary"], customization: ["#caller-image span"] } },
  combobox: {
    "aria-required-children": { filtering: ["#unmatched [role=listbox]"] },
    "color-contrast": { filtering: ["#unmatched [role=presentation]"] },
    label: { filtering: ["#matching input[role=combobox]", "#unmatched input[role=combobox]"], states: ["#selected input[role=combobox]"] },
  },
  date_picker: { "color-contrast": { overview: segments("#picker"), states: segments("#disabled") } },
  drawer: { "color-contrast": { showcase: [".drawer:not(.drawer-end) [role=dialog] p", ".drawer-end [role=dialog] p"] } },
  dropdown_menu: { "color-contrast": {
    items: [archive("")], placements: sides.map(archive), alignments: alignments.map(archive),
    sizes: variants("size", sizes).map(archive), appearance: variants("appearance", [1]).map(archive),
    customization: [archive("#caller-attributes")],
  } },
  indicator: { "aria-prohibited-attr": {
    content: [".indicator-item[aria-label=Online]"], customization: ["#caller-indicator .indicator-item[aria-label=Online]"],
  } },
  navbar: { "landmark-unique": { colors: ["[role=navigation]"] } },
  // Independent forms repeat the summary landmark. The specialized scans
  // in schemaform_daisyui.spec.ts also exercise individual submitted forms.
  schemaform_daisyui: { "landmark-unique": { overview: ["[data-finding-summary]"] } },
  schemaform_daisyui_collection: { "landmark-unique": { overview: ["[data-finding-summary]"] } },
  select: {
    "aria-input-field-name": {
      options: ["[role=listbox]"], placements: lists(sides), alignments: lists(alignments),
      list: lists([...variants("list-size", sizes), ...variants("appearance", [1, 2])]),
      states: ["#selected [role=listbox]", "#caller-attributes[role=listbox]"],
    },
    "color-contrast": {
      options: titles([""]), placements: titles(sides), alignments: titles(alignments),
      list: titles([...variants("list-size", sizes), ...variants("appearance", [1])]),
      states: titles(["#selected", "#caller-attributes"]),
    },
  },
  stat: { "color-contrast": { directions: variants("direction", [1, 2], " .stat-figure"), customization: ["#caller-figure"] } },
  table: { "scrollable-region-focusable": {
    pinning: [...variants("row-pinning", [1, 2]), ...variants("column-pinning", [1, 2]), "#combined-pinning-wrapper"],
    overflow: ["#caller-overflow-wrapper"],
  } },
  tabs: {
    "aria-required-children": {
      overview: ["[role=tablist]"], appearances: variants("appearance", [1, 2, 3, 4], "[role=tablist]"),
      panels: variants("panel", [1, 2], "[role=tablist]"), controlled: ["#controlled"], customization: ["#caller-attributes"],
    },
    "color-contrast": { appearances: tabs("Box"), customization: tabs("Caller") },
  },
  toast: { "landmark-unique": { overview: [".toast[role=region]"] } },
  tooltip: { "color-contrast": { colors: [".tooltip-secondary [role=tooltip]"] } },
};

// Axe selectors are transport only. Resolve both sides in the same document
// and match by element identity, consuming each finding exactly once.
function differences(page: Page, violations: Result[], baseline: Findings) {
  const targets = violations.flatMap(({ id, nodes }) => nodes.map(({ target }) => ({ id, target })));
  return page.evaluate(({ targets, baseline }) => {
    const remaining = targets.map(({ id, target }) => {
      const nodes = target.length === 1 && typeof target[0] === "string" ? document.querySelectorAll(target[0]) : [];
      return { id, target, element: nodes.length === 1 ? nodes[0] : null };
    });
    const errors: string[] = [];
    for (const [rule, examples] of Object.entries(baseline)) {
      for (const [slug, entries] of Object.entries(examples)) {
        const root = document.querySelector(`[data-example="${slug}"] [data-example-content]`);
        for (const entry of entries) {
          const { selector, text } = typeof entry === "string" ? { selector: entry, text: undefined } : entry;
          const matches = [...(root?.querySelectorAll(selector) ?? [])].filter(el => !text || el.textContent === text);
          const index = remaining.findIndex(({ id, element }) => id === rule && matches[0] === element);
          if (matches.length !== 1 || index < 0) {
            errors.push(`Missing or ambiguous: ${rule} / ${slug} / ${JSON.stringify(entry)}`);
          } else {
            remaining.splice(index, 1);
          }
        }
      }
    }
    return errors.concat(remaining.map(({ id, target }) => `Unexpected: ${id} / ${JSON.stringify(target)}`));
  }, { targets, baseline });
}

test("catalog Examples have no new axe findings", async ({ page }, info) => {
  test.setTimeout(5 * 60 * 1000);
  const pages = new Map((await addresses(page)).map(({ component, path }) => [component, path]));
  for (const [component, path] of pages) {
    // fab.spec.ts already scans the full page closed and after each trigger opens.
    if (component === "fab") continue;
    await test.step(component, async () => {
      // Avoid intermediate opacity during contrast checks. Closed details
      // in Menu can suspend animations indefinitely when quiesced.
      await openPreview(page, { component, path, theme: "light" }, component === "menu" ? "running" : "still");
      const { violations } = await new AxeBuilder({ page }).include("[data-example-content]").analyze();
      if (violations.length) {
        info.annotations.push({ type: "axe", description: `${component}: ${violations.map(v => v.id).join(", ")}` });
        await info.attach(`${component} axe findings`, { body: JSON.stringify(violations), contentType: "application/json" });
      }
      if (!known[component]) {
        expect.soft(violations, component).toEqual([]);
        return;
      }
      expect.soft(await differences(page, violations, known[component]), component).toEqual([]);
    });
  }
});

test("moving an inherited contrast failure to a different Alert is a regression", async ({ page }) => {
  await openPreview(page, { component: "alert", theme: "light" });
  const scan = async () => (await new AxeBuilder({ page }).include("[data-example-content]").analyze()).violations;
  const before = await scan();
  const alert = page.locator("#default-alert");
  await alert.evaluate((el: HTMLElement) => el.style.cssText = "color: #aaa; background: white");
  const extra = await scan();
  expect(await differences(page, extra, known.alert)).toEqual([expect.stringContaining("Unexpected: color-contrast")]);
  await page.locator("[data-example=overview] .alert-success").evaluate((el: HTMLElement) => el.style.color = "black");
  const after = await scan();
  const contrast = (results: Result[]) => results.find(v => v.id === "color-contrast")!.nodes;
  expect(contrast(after)).toHaveLength(contrast(before).length);
  expect(await differences(page, after, known.alert)).toEqual([
    expect.stringContaining("Missing or ambiguous: color-contrast / overview /"),
    expect.stringContaining("Unexpected: color-contrast"),
  ]);
  await alert.evaluate(el => el.removeAttribute("style"));
  const resolved = await scan();
  const reduced = { "color-contrast": { appearance: known.alert["color-contrast"].appearance } };
  expect(await differences(page, resolved, known.alert)).toEqual([expect.stringContaining("Missing or ambiguous:")]);
  expect(await differences(page, resolved, reduced)).toEqual([]);
  await alert.evaluate(el => el.setAttribute("role", "invalid-role"));
  expect(await differences(page, await scan(), reduced)).toEqual([expect.stringContaining("Unexpected: aria-roles")]);
});
