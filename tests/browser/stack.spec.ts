import { expect, test } from "@playwright/test";

import { axis, computedStyle, openPreview } from "./preview";

test.beforeEach(async ({ page }) => {
  await openPreview(page, { component: "stack" });
});

test("each placement exposes the corresponding edge behind the front layer", async ({ page }) => {
  const offsets = await axis(page, "placement").evaluateAll((stacks) =>
    stacks.map((stack) => {
      const [front, , back] = Array.from(stack.children, (node) => node.getBoundingClientRect());
      return [
        Math.sign(back.x + back.width / 2 - front.x - front.width / 2),
        Math.sign(back.y + back.height / 2 - front.y - front.height / 2),
      ];
    }),
  );
  expect(offsets).toEqual([[0, 1], [0, -1], [-1, 0], [1, 0]]);
});

test("later cards share the back grid area without additional offsets", async ({ page }) => {
  const stack = page.locator("#proofs");
  await expect(stack).toHaveAttribute("title", "Four print proofs");
  await expect(stack).toHaveCSS("width", "224px");
  const cards = stack.locator(":scope > .card");
  expect(await computedStyle(cards, "opacity")).toEqual(["1", "0.9", "0.7", "0.7"]);
  expect(await computedStyle(cards, "z-index")).toEqual(["3", "2", "auto", "auto"]);
  expect(await computedStyle(cards, "grid-row-start")).toEqual(["1", "2", "3", "3"]);
  expect(await cards.nth(2).boundingBox()).toEqual(await cards.last().boundingBox());
});
