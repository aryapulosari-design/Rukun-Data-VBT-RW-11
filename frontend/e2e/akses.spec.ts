import { watch } from "./contract";
import { test, expect, type Page } from "@playwright/test";
import { AxeBuilder } from "@axe-core/playwright";
import { TOTP } from "otpauth";
import { randomUUID } from "node:crypto";
import {
  readFileSync,
  writeFileSync,
  existsSync,
  readdirSync,
  mkdirSync,
} from "node:fs";
const docs = "../docs/screenshots";
const mailbox = "../.local/mail-rd_e2e";
const secretFile = "../.local/e2e-identity.json";
const screenshot = async (page: Page, name: string) => {
  await page.evaluate(() => document.fonts.ready);
  expect(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= innerWidth,
    ),
  ).toBe(true);
  await page.screenshot({
    path: docs + "/" + name + ".png",
    fullPage: name.startsWith("masuk-"),
  });
};
async function axe(page: Page) {
  const result = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21aa"])
    .analyze();
  expect(
    result.violations.map((v) => [v.id, v.nodes.map((n) => n.target)]),
  ).toEqual([]);
}
test("Masuk di enam ukuran, keyboard, validasi dan pemulihan", async ({
  page,
}) => {
  mkdirSync(docs, { recursive: true });
  await page.goto("/masuk");
  await expect(page.getByRole("heading", { level: 1 })).toHaveText(
    "Selamat datang kembali",
  );
  for (const width of [360, 390, 768, 1024, 1366, 1440]) {
    await page.setViewportSize({
      width,
      height:
        width < 768 ? 820 : width === 768 ? 1024 : width === 1366 ? 768 : 900,
    });
    await page.evaluate(() =>
      Promise.all([...document.images].map((i) => i.decode())),
    );
    await screenshot(page, "masuk-" + width);
    if ([360, 1366].includes(width)) await axe(page);
  }
  await page.keyboard.press("Tab");
  await expect(page.getByLabel("Alamat email")).toBeFocused();
  await page.getByRole("button", { name: "Masuk", exact: true }).click();
  await expect(
    page.getByText("Masukkan alamat email yang valid."),
  ).toBeVisible();
  await page.getByText("Lupa kata sandi?").click();
  await page
    .getByLabel("Alamat email")
    .fill("bantuan-" + randomUUID() + "@example.test");
  await page.getByText("Kirim tautan").click();
  await expect(
    page.getByRole("heading", { name: "Periksa email Anda" }),
  ).toBeVisible();
});
function letter(address: string) {
  const mail = readdirSync(mailbox)
    .map((file) => JSON.parse(readFileSync(mailbox + "/" + file, "utf8")))
    .find(
      (m) =>
        m.to === address && m.url.startsWith("http://localhost:5173/aktivasi#"),
    );
  if (!mail) throw Error("Undangan uji tidak ditemukan");
  return mail.url as string;
}
type Account = { email: string; password: string; seed: string };
async function activate(page: Page, email: string) {
  await page.goto(letter(email));
  const seed = await page.locator("code").innerText();
  if (new TOTP({ secret: seed }).remaining() < 3500)
    await page.waitForTimeout(3700);
  const password = randomUUID();
  await page.getByLabel("Kata sandi baru", { exact: true }).fill(password);
  await page
    .getByLabel("Kode verifikasi")
    .fill(new TOTP({ secret: seed }).generate());
  await page.getByRole("button", { name: "Aktifkan akun" }).click();
  await expect(
    page.getByRole("heading", { name: "Simpan kode pemulihan" }),
  ).toBeVisible();
  await page.getByText("Kode sudah saya simpan. Masuk").click();
  return { email, password, seed };
}
async function login(page: Page, account: Account) {
  await page.goto("/masuk");
  await page.getByLabel("Alamat email").fill(account.email);
  await page.getByLabel("Kata sandi", { exact: true }).fill(account.password);
  await page.getByRole("button", { name: "Masuk", exact: true }).click();
  await expect(
    page.getByRole("heading", { name: "Verifikasi dua langkah" }),
  ).toBeVisible();
  const totp = new TOTP({ secret: account.seed });
  if (totp.remaining() < 3000)
    await page.waitForTimeout(totp.remaining() + 100);
  const remember = page.getByRole("checkbox", { name: /Ingat perangkat/ });
  await expect(remember).not.toBeChecked();
  if (account.email === "platform@example.test") await remember.check();
  await page.getByLabel("Kode verifikasi").fill(totp.generate());
  await page.getByRole("button", { name: "Verifikasi dan masuk" }).click();
  await expect(page.getByRole("navigation")).toBeVisible();
}
test("Aktivasi MFA, tambah RW, RT, undang Admin RW dan logout", async ({
  page,
}) => {
  const ready = await page.request.get("/api/health/ready");
  expect(ready.status(), "API uji belum siap").toBe(200);
  expect(
    ready.headers()["x-rukundata-e2e"],
    "Hentikan API lokal dan jalankan scripts/start.ps1 -ProfileName e2e",
  ).toBe("1");
  expect(existsSync(mailbox), "Kotak surat E2E belum tersedia").toBe(true);
  const verify = await watch(page);
  const account: Account = existsSync(secretFile)
    ? JSON.parse(readFileSync(secretFile, "utf8"))
    : await activate(page, "platform@example.test");
  if (!existsSync(secretFile))
    writeFileSync(secretFile, JSON.stringify(account), {
      mode: 0o600,
      flag: "wx",
    });
  await login(page, account);
  const saved = (await page.context().cookies()).find(
    (c) => c.name === "rd_session",
  );
  expect(saved?.expires).toBeGreaterThan(Date.now() / 1000 + 29 * 86400);
  expect(saved?.httpOnly && saved.secure).toBe(true);
  await page.goto("/masuk");
  await expect(page.getByText("Ringkasan platform")).toBeVisible();
  await page.setViewportSize({ width: 1366, height: 850 });
  await expect(page.getByText("Ringkasan platform")).toBeVisible();
  const code = randomUUID();
  const name =
    "Kelurahan Latihan " +
    String.fromCharCode(65 + (parseInt(code.slice(0, 2), 16) % 26)) +
    " " +
    code.slice(-3).toUpperCase();
  const dialog = page.getByRole("dialog");
  await page.getByRole("button", { name: "Tambah RW" }).click();
  await dialog.getByLabel("Kelurahan dan kota").fill(name);
  await dialog.getByLabel("Kode kelurahan").fill(code);
  await dialog.getByLabel("Nomor RW").fill("11");
  await dialog.getByRole("button", { name: "Tambah RW" }).click();
  await expect(dialog).toBeHidden();
  const row = page.getByRole("listitem").filter({ hasText: name });
  await row.getByRole("button", { name: "Tambah RT" }).click();
  await dialog.getByLabel("Nomor awal").fill("02");
  await dialog.getByLabel("Nomor akhir").fill("01");
  await expect(
    dialog.getByRole("button", { name: "Tambah RT" }),
  ).toBeDisabled();
  await dialog.getByLabel("Nomor awal").fill("01");
  await dialog.getByLabel("Nomor akhir").fill("18");
  await expect(dialog.getByRole("status")).toContainText(
    "18 RT akan ditambahkan",
  );
  await screenshot(page, "tambah-rt-1366");
  await dialog.getByRole("button", { name: "Tambah RT" }).click();
  await expect(dialog).toBeHidden();
  await expect(row).toContainText("18 RT");
  await row.getByRole("button", { name: "Tambah RT" }).click();
  await dialog.getByLabel("Nomor awal").fill("01");
  await expect(dialog.getByRole("status")).toContainText("RT 01 sudah ada");
  await expect(
    dialog.getByRole("button", { name: "Tambah RT" }),
  ).toBeDisabled();
  await dialog.getByRole("button", { name: "Batal" }).click();
  const email = code + "@example.test";
  await row.getByRole("button", { name: "Undang" }).click();
  await dialog.getByLabel("Nama pengurus").fill("Admin Uji");
  await dialog.getByLabel("Alamat email").fill(email);
  await dialog.getByRole("button", { name: "Kirim undangan" }).click();
  await expect(dialog).toBeHidden();
  await page.reload();
  await expect(page.getByText("Ringkasan platform")).toBeVisible();
  const secondTab = await page.context().newPage();
  await secondTab.goto("/masuk");
  await expect(secondTab.getByText("Ringkasan platform")).toBeVisible();
  await page.bringToFront();
  await screenshot(page, "platform-1366");
  await axe(page);
  await page.getByRole("button", { name: "Akun", exact: true }).click();
  await page.getByRole("button", { name: "Keluar", exact: true }).click();
  await expect(page.getByText("Selamat datang kembali")).toBeVisible();
  await expect(secondTab.getByText("Selamat datang kembali")).toBeVisible();
  await secondTab.close();
  await page.setViewportSize({ width: 390, height: 844 });
  const admin = await activate(page, email);
  await login(page, admin);
  expect(
    (await page.context().cookies()).find((c) => c.name === "rd_session")
      ?.expires,
  ).toBe(-1);
  await expect(page.getByRole("heading", { level: 1 })).toContainText(name);
  await expect(page.getByRole("button", { name: "Tambah RW" })).toHaveCount(0);
  await screenshot(page, "admin-rw-390");
  await axe(page);
  await page.getByRole("button", { name: "Tambah RT" }).click();
  await dialog.getByLabel("Nomor awal").fill("19");
  await expect(dialog.getByRole("status")).toHaveText(
    "RT 19 akan ditambahkan.",
  );
  await expect(dialog.getByRole("button", { name: "Tambah RT" })).toBeEnabled();
  await screenshot(page, "tambah-rt-390");
  await axe(page);
  await dialog.getByRole("button", { name: "Batal" }).click();
  await expect(dialog).toBeHidden();
  await page.getByRole("button", { name: "Pengurus", exact: true }).click();
  for (const role of ["ketua_rt", "sekretaris"]) {
    await page.getByRole("button", { name: "Undang pengurus" }).click();
    await dialog
      .getByLabel("Nama pengurus")
      .fill(role === "ketua_rt" ? "Ketua Uji" : "Sekretaris Uji");
    await dialog.getByLabel("Alamat email").fill(role + email);
    await dialog.getByLabel("Jabatan").selectOption(role);
    await dialog.getByRole("button", { name: "Kirim undangan" }).click();
    await expect(dialog).toBeHidden();
  }
  await page.getByRole("button", { name: "Akun", exact: true }).click();
  await page.getByRole("button", { name: "Keluar", exact: true }).click();
  await expect(page.getByText("Selamat datang kembali")).toBeVisible();
  for (const role of ["ketua_rt", "sekretaris"]) {
    const person = await activate(page, role + email);
    await login(page, person);
    await expect(page.getByRole("heading", { level: 1 })).toContainText(
      "RT 01",
    );
    await expect(
      page.getByRole("button", { name: "Pengurus", exact: true }),
    ).toHaveCount(0);
    await screenshot(page, role + "-390");
    if (role === "sekretaris") {
      await page.getByRole("button", { name: "Periksa izin" }).click();
      await page.getByText("Ajukan izin").click();
      await dialog.getByLabel("Alasan").fill("Pendataan simulasi");
      await dialog.getByRole("button", { name: "Ajukan izin" }).click();
      await expect(dialog).toBeHidden();
      await expect(page.getByText(/Pendataan simulasi/)).toBeVisible();
    }
    await page.getByRole("button", { name: "Akun", exact: true }).click();
    await page
      .getByRole("button", { name: "Keluar dari semua perangkat" })
      .click();
    await dialog
      .getByRole("button", { name: "Keluar dari semua perangkat" })
      .click();
    await expect(page.getByText("Selamat datang kembali")).toBeVisible();
  }
  verify();
  await page.goBack();
  await expect(page.getByRole("navigation")).toHaveCount(0);
  expect(
    await page.evaluate(() => localStorage.length + sessionStorage.length),
  ).toBe(0);
});
