import { test, expect } from "@playwright/test";

for (const remember_seconds of [0, 2592000]) {
  test(
    "Keluar menutup beranda tab lain, durasi " + remember_seconds,
    async ({ context, page }) => {
      let active = true;
      await context.route("**/api/v1/**", async (route) => {
        const req = route.request();
        if (req.method() === "DELETE") {
          active = false;
          return route.fulfill({ json: { status: "logged_out" } });
        }
        if (!active)
          return route.fulfill({
            status: 401,
            json: { code: "SESSION_EXPIRED", message: "Sesi berakhir" },
          });
        const json = req.url().endsWith("/dashboard")
          ? {
              id: "tugas",
              data: { rws: [], rts: [], grants: [], role: "super_admin" },
            }
          : {
              active: "tugas",
              remember_seconds,
              name: "Pengurus Latihan",
              contexts: [
                { id: "tugas", role: "super_admin", region: "Wilayah latihan" },
              ],
            };
        await route.fulfill({ json });
      });
      const other = await context.newPage();
      await other.goto("/masuk");
      await expect(other.getByText("Ringkasan platform")).toBeVisible();
      await page.goto("/akun");
      await expect(
        page.getByText(
          remember_seconds ? /Perangkat ini diingat sampai/ : /Sesi biasa/,
        ),
      ).toBeVisible();
      await page.getByRole("button", { name: "Keluar", exact: true }).click();
      await expect(page.getByText("Selamat datang kembali")).toBeVisible();
      await expect(other.getByText("Selamat datang kembali")).toBeVisible({
        timeout: 3000,
      });
      await expect(other.getByRole("navigation")).toHaveCount(0);
    },
  );
}
