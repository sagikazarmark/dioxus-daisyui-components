import { expect, type Locator, test } from "@playwright/test";

import { axis, openPreview } from "./preview";

async function enter(control: Locator, text: string) {
  // WebKit's minlength follows real keystrokes. Firefox can retain focus on
  // the last tabbable control when Tab moves to the browser chrome.
  await control.click();
  await control.selectText();
  await control.pressSequentially(text);
  await control.page().getByRole("heading", { name: "Validator", exact: true }).click();
}

test("native user validity paints the opted-in Input without changing producer validity", async ({ page }) => {
  await openPreview(page, { component: "validator" });
  const email = page.locator("#email");
  const hint = page.locator("#email-hint");
  await expect(email).toHaveAccessibleDescription("Enter a complete email address.");
  await expect(email).toHaveAttribute("required");
  await expect(hint).toHaveClass(/font-medium/);
  await expect(hint).toBeHidden();
  expect(await email.evaluate(el => el.matches(":invalid:not(:user-invalid)"))).toBe(true);
  const color = () => email.evaluate(el => getComputedStyle(el).getPropertyValue("--input-color").trim());
  const initial = await color();
  await enter(email, "unfinished");
  await expect(hint).toBeVisible();
  await expect(email).toHaveAttribute("aria-invalid", "false");
  await expect(email).not.toHaveClass(/input-error/);
  const invalid = await color();
  expect(invalid).not.toEqual(initial);
  await enter(email, "reader@example.org");
  await expect(hint).toBeHidden();
  expect(await email.evaluate(el => el.matches(":user-valid"))).toBe(true);
  expect([initial, invalid]).not.toContain(await color());
  await openPreview(page, { component: "input" });
  await expect(page.locator("[data-example-content] input.input").first()).toBeVisible();
  await expect(page.locator("[data-example-content] .validator")).toHaveCount(0);
});

test("each hint responds only to its own pattern, with or without reserved space", async ({ page }) => {
  await openPreview(page, { component: "validator" });
  const groups = axis(page, "layout");
  await expect(groups).toHaveCount(2);
  const reserved = groups.first().locator(".validator-hint");
  const collapsed = groups.last().locator(".validator-hint");
  await expect(reserved).toHaveCSS("visibility", "hidden");
  expect(await reserved.evaluate(el => el.clientHeight)).toBeGreaterThan(0);
  await expect(collapsed).toHaveCSS("display", "none");
  await enter(groups.first().locator("input"), "sea");
  await expect(reserved).toBeVisible();
  await expect(collapsed).toBeHidden();
  await enter(groups.last().locator("input"), "42");
  await expect(collapsed).toBeVisible();
  await enter(groups.first().locator("input"), "SEA");
  await expect(reserved).toBeHidden();
  await expect(collapsed).toBeVisible();
  await enter(groups.last().locator("input"), "LAX");
  await expect(collapsed).toHaveCSS("display", "none");
});

test("descendant constraints and explicit ARIA invalidity both reach the styled box", async ({ page }) => {
  await openPreview(page, { component: "validator" });
  const quantity = page.getByRole("spinbutton");
  const hint = page.locator("#copies-hint");
  await expect(quantity).toHaveAccessibleDescription("Choose between 1 and 10 copies.");
  await expect(quantity.locator("..")).toHaveClass(/\bvalidator\b/);
  await enter(quantity, "11");
  await expect(hint).toBeVisible();
  await enter(quantity, "4");
  await expect(hint).toBeHidden();
  await quantity.evaluate(el => el.setAttribute("aria-invalid", "true"));
  await expect(hint).toBeVisible();
  await quantity.evaluate(el => el.setAttribute("aria-invalid", "false"));
  await expect(hint).toBeHidden();
  await enter(page.locator("#message"), "Hi");
  await expect(page.locator("#message-hint")).toBeVisible();
  await enter(page.locator("#message"), "Hello");
  await expect(page.locator("#message-hint")).toBeHidden();
});
