import { defineConfig } from "@playwright/test";
export default defineConfig({
  testDir: "e2e",
  workers: 1,
  reporter: "list",
  timeout: 120000,
  expect: { timeout: 12000 },
  use: {
    baseURL: "http://localhost:5173",
    channel: process.env.CI ? undefined : "chrome",
    trace: "off",
    screenshot: "off",
    video: "off",
  },
});
