import { expect, test } from "@playwright/test";

import { openPreview } from "./preview";

test("window dots are decorative and the content is a direct child", async ({ page }) => {
  await openPreview(page, { component: "mockup_window" });
  const frame = page.locator("#window.mockup-window");
  await expect(frame).toHaveCSS("border-top-width", "1px");
  await expect(frame).toHaveCSS("flex-direction", "column");
  await expect(frame.locator(":scope > p:only-child")).toHaveText("Ready to print");
  expect(await frame.evaluate(el => getComputedStyle(el, "::before").boxShadow)).not.toBe("none");
  const notes = page.locator("#notes.mockup-window");
  await expect(notes.getByRole("listitem")).toHaveCount(2);
  await expect(notes).not.toHaveCSS("background-color",
    await notes.locator("article").evaluate(el => getComputedStyle(el).backgroundColor));
  expect((await notes.boundingBox())!.width).toBeLessThan((await frame.boundingBox())!.width);
});
