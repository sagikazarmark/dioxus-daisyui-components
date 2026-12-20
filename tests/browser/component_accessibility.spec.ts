import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";

import { addresses, openPreview } from "./preview";

// Existing findings on afb9045, reproduced on all three engines. No rules
// are disabled. Keep the debt specific to a rule, Example and node count;
// remove entries as the underlying Examples or Primitives are corrected.
type Findings = Record<string, Record<string, number>>;
const known: Record<string, Findings> = {
  alert: { "color-contrast": { overview: 1, appearance: 1 } },
  calendar: { "color-contrast": {
    overview: 1, dates: 1, range: 2, days: 6, appearance: 1, layout: 8, months: 4, states: 7, controlled: 1,
  } },
  chat: { "color-contrast": { colors: 1, customization: 1 } },
  combobox: {
    "aria-required-children": { filtering: 1 },
    "color-contrast": { filtering: 1 },
    label: { filtering: 2, states: 1 },
  },
  date_picker: { "color-contrast": { overview: 3, states: 3 } },
  drawer: { "color-contrast": { showcase: 2 } },
  dropdown_menu: { "color-contrast": { items: 1, placements: 4, alignments: 3, sizes: 5, appearance: 1, customization: 1 } },
  indicator: { "aria-prohibited-attr": { content: 1, customization: 1 } },
  navbar: { "landmark-unique": { colors: 1 } },
  // Independent forms repeat the summary landmark. The specialized scans
  // in schemaform_daisyui.spec.ts also exercise individual submitted forms.
  schemaform_daisyui: { "landmark-unique": { overview: 1 } },
  schemaform_daisyui_collection: { "landmark-unique": { overview: 1 } },
  select: {
    "aria-input-field-name": { options: 1, placements: 4, alignments: 3, list: 7, states: 2 },
    "color-contrast": { options: 2, placements: 8, alignments: 6, list: 12, states: 4 },
  },
  stat: { "color-contrast": { directions: 2, customization: 1 } },
  table: { "scrollable-region-focusable": { pinning: 5, overflow: 1 } },
  tabs: {
    "aria-required-children": { overview: 1, appearances: 4, panels: 2, controlled: 1, customization: 1 },
    "color-contrast": { appearances: 2, customization: 2 },
  },
  toast: { "landmark-unique": { overview: 1 } },
  tooltip: { "color-contrast": { colors: 1 } },
};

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
      const actual: Findings = {};
      for (const { id, nodes } of violations) {
        const counts = actual[id] = {} as Record<string, number>;
        const slugs = await page.evaluate(targets => targets.map(selector =>
          document.querySelector(selector)?.closest("[data-example]")?.getAttribute("data-example") ?? "unknown"
        ), nodes.map(node => String(node.target[0])));
        for (const slug of slugs) counts[slug] = (counts[slug] ?? 0) + 1;
      }
      expect.soft(actual, component).toEqual(known[component]);
    });
  }
});
