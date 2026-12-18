import { expect, test } from "@playwright/test";

import { openPreview } from "./preview";

test("prefixes decorate pre elements without changing the selectable source", async ({ page }) => {
  await openPreview(page, { component: "mockup_code" });
  const command = page.locator("#command.mockup-code");
  await expect(command).toHaveClass(/w-full/);
  await expect(command.locator(":scope > pre[data-prefix='$'] > code")).toHaveText("cargo check");
  const session = page.locator("#session > pre");
  await expect(session).toHaveCount(3);
  await expect(session.nth(1).locator("code > strong")).toHaveText("3 tests");
  await expect(session.last()).not.toHaveAttribute("data-prefix");
  const prefixes = await session.evaluateAll(lines =>
    lines.map(line => getComputedStyle(line, "::before").display));
  expect(prefixes).toEqual(["inline-block", "inline-block", "inline"]);
  const line = page.locator("#source > pre#highlight");
  await expect(line).toHaveAttribute("data-prefix", "2");
  await expect(line).toHaveCSS("white-space", "pre");
  expect(await line.locator("code").textContent()).toBe("    <h2>Light & shadow</h2>");
  await expect(line.locator("h2")).toHaveCount(0);
  await expect(line).not.toHaveCSS("background-color",
    await session.last().evaluate(el => getComputedStyle(el).backgroundColor));
  expect(await page.locator("#source").evaluate(el => el.scrollWidth > el.clientWidth)).toBe(true);
});
