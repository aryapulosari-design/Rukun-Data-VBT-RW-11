import { afterEach, expect, it, vi } from "vitest";
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import Page from "./Page";
it("menjelaskan tautan lama dan menghapus fragmen URL", async () => {
  history.replaceState(null, "", "/aktivasi#undangan-uji");
  vi.stubGlobal(
    "fetch",
    vi.fn(async () =>
      Response.json(
        { code: "LINK_EXPIRED", message: "Tautan kedaluwarsa" },
        { status: 410 },
      ),
    ),
  );
  render(<Page />);
  expect(
    await screen.findByRole("heading", { name: "Tautan tidak berlaku" }),
  ).toBeTruthy();
  expect(location.hash).toBe("");
});
it("menahan isian salah tanpa mengirim ke server", async () => {
  const user = userEvent.setup();
  const request = vi.fn();
  vi.stubGlobal("fetch", request);
  render(<Page />);
  await user.click(screen.getByRole("button", { name: "Masuk" }));
  expect(
    await screen.findByText("Masukkan alamat email yang valid."),
  ).toBeTruthy();
  expect(request).not.toHaveBeenCalled();
});
it("menawarkan perangkat pribadi hanya sesudah sandi dan mengirim pilihan saat MFA", async () => {
  const user = userEvent.setup();
  const request = vi.fn<(url: string, init: RequestInit) => Promise<Response>>(async () =>
    Response.json({ status: "mfa_required", challenge_id: "test" }),
  );
  vi.stubGlobal("fetch", request);
  const done = vi.fn();
  render(<Page onLogin={done} />);
  await user.type(screen.getByLabelText("Alamat email"), "uji@example.test");
  await user.type(screen.getByLabelText("Kata sandi"), "latihan-sintetis");
  await user.click(screen.getByRole("button", { name: "Masuk" }));
  const remember = await screen.findByRole("checkbox", {
    name: /Ingat perangkat/,
  });
  expect((remember as HTMLInputElement).checked).toBe(false);
  await user.click(remember);
  await user.type(screen.getByLabelText("Kode verifikasi"), "123456");
  await user.click(
    screen.getByRole("button", { name: "Verifikasi dan masuk" }),
  );
  expect(
    JSON.parse(String(request.mock.calls[1][1].body)).remember_device,
  ).toBe(true);
  expect(done).toHaveBeenCalledOnce();
});
it("menampilkan pesan sesi berakhir", () => {
  render(<Page notice="Sesi berakhir. Silakan masuk kembali." />);
  expect(screen.getByRole("alert").textContent).toContain("Sesi berakhir");
});
afterEach(() => {
  cleanup();
  history.replaceState(null, "", "/masuk");
  vi.unstubAllGlobals();
});
it("menampilkan akses undangan tanpa pendaftaran atau pilihan jabatan", async () => {
  const user = userEvent.setup();
  render(<Page />);
  expect(
    await screen.findByRole("heading", { name: "Selamat datang kembali" }),
  ).toBeTruthy();
  expect(screen.queryByRole("combobox")).toBeNull();
  expect(screen.queryByText(/daftar akun|registrasi/i)).toBeNull();
  const password = screen.getByLabelText("Kata sandi") as HTMLInputElement;
  expect(password.type).toBe("password");
  await user.click(
    screen.getByRole("button", { name: "Tampilkan kata sandi" }),
  );
  expect(password.type).toBe("text");
  await user.click(screen.getByText("Lupa kata sandi?"));
  expect(
    await screen.findByRole("heading", { name: "Lupa kata sandi?" }),
  ).toBeTruthy();
});
