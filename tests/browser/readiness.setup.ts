import { expect, test } from "@playwright/test";

// dx serves a loading page with HTTP 200 while compiling. Its WebSocket sends
// the current build state on connection, then updates as the build progresses.
async function waitForBuild(baseURL: string | undefined) {
  const url = new URL("/_dioxus/build_status", baseURL);
  url.protocol = url.protocol === "https:" ? "wss:" : "ws:";

  const socket = new WebSocket(url);
  try {
    await new Promise<void>((resolve, reject) => {
      socket.onerror = () => reject(new Error(`Cannot connect to ${url}`));
      socket.onclose = () => reject(new Error(`${url} closed before Ready`));
      socket.onmessage = ({ data }) => {
        try {
          const status = JSON.parse(data);
          if (status.type === "Ready") resolve();
          if (status.type === "BuildError") reject(new Error(status.data.error));
        } catch (error) {
          reject(error);
        }
      };
    });
  } finally {
    socket.close();
  }
}

test("demo starts and renders the catalog", async ({ page, baseURL }) => {
  await waitForBuild(baseURL);
  const response = await page.goto("/", { waitUntil: "commit" });
  expect(response?.status()).toBe(200);
  await page.locator("[data-page-catalog]").waitFor({ state: "attached", timeout: 60_000 });
});
