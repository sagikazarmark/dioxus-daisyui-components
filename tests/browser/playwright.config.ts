import { defineConfig, devices } from "@playwright/test";

/**
 * Seam 2: the demo in a real browser.
 *
 * See docs/adr/0007-acceptance-testing-is-fully-automated.md. There are two ways
 * in, and both pin the same playwright release, so both drive the browsers that
 * release was tested against:
 *
 * `just check-browser` (`./scripts/check-browser.sh`) builds the preview twice
 * and runs the whole suite, rendering specs included, inside the pinned
 * container. It is the only entry point they run under, because it is the one
 * that records the baselines they are compared against.
 *
 * `just demo e2e` uses devenv's browsers against the running demo:serve process.
 * It records no baselines, so the rendering specs skip themselves there.
 */

// Only the screenshot container supplies its own static build.
const container = !!process.env.PINNED_CONTAINER;
const localURL = "http://127.0.0.1:8080";
const baseURL = container ? localURL : process.env.PLAYWRIGHT_BASE_URL ?? localURL;
const dependencies = container ? [] : ["readiness"];
const output = "../../demo/build/playwright";

// The rendering specs, which are the only ones that do not run on every
// engine. ADR-0007 records why screenshots are page-level and single-engine.
const rendering = "**/rendering.spec.ts";

export default defineConfig({
  testDir: ".",
  outputDir: container ? "./test-results" : `${output}/test-results`,
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  retries: process.env.CI ? 2 : 0,
  // The HTML report is what CI uploads from a failed run, and what a local run
  // leaves behind to open; the list reporter is what either one reads while it
  // goes.
  reporter: [
    ["list"],
    ["html", { open: "never", outputFolder: container ? "./playwright-report" : `${output}/report` }],
  ],
  timeout: 60 * 1000,
  expect: { timeout: 15 * 1000 },

  use: {
    baseURL,
    trace: "on-first-retry",
    screenshot: "only-on-failure",
  },

  // Baselines are not committed. They are rendered from the base commit at the
  // start of every run and land here, which is why this directory is ignored:
  // what a run compares against is the preview as it was before the change,
  // rather than an image somebody remembered to renew.
  snapshotPathTemplate: "{testDir}/screenshots/{arg}{ext}",

  projects: [
    ...(container ? [] : [
      {
        name: "readiness",
        testMatch: /readiness\.setup\.ts/,
        timeout: 600_000,
      },
    ]),
    {
      name: "chromium",
      dependencies,
      use: { ...devices["Desktop Chrome"] },
      testIgnore: rendering,
    },
    {
      name: "firefox",
      dependencies,
      use: { ...devices["Desktop Firefox"] },
      testIgnore: rendering,
    },
    {
      name: "webkit",
      dependencies,
      use: { ...devices["Desktop Safari"] },
      testIgnore: rendering,
    },
    {
      name: "rendering",
      use: { ...devices["Desktop Chrome"] },
      testMatch: rendering,
      // One test takes one screenshot per component page per theme, and the
      // registry keeps growing, so this one is budgeted by the size of the
      // registry rather than by the minute every other spec gets.
      timeout: 5 * 60 * 1000,
    },
  ],

  // A run serves two different builds in turn (the base commit's, to record
  // the baselines, and then the change's, to compare against them) so which
  // build is on the port is the whole meaning of a pass. An existing server is
  // never reused: attaching to the previous pass's would compare a build
  // against itself.
  webServer: container ? {
    command: "node ./serve.mjs",
    url: baseURL,
    reuseExistingServer: false,
    stdout: "pipe",
  } : undefined,
});
