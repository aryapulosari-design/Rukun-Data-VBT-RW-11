import { useState, useEffect } from "react";
import {
  ArrowLeft,
  ArrowRight,
  Eye,
  EyeOff,
  LockKeyhole,
  Mail,
  ShieldCheck,
  CircleCheck,
  LoaderCircle,
  KeyRound,
} from "lucide-react";
import { useForm } from "react-hook-form";
import { z } from "zod";
import { Button } from "../../components/ui/button";
import { api, roles, Problem, type Enrollment, type Session } from "./api";

type Step =
  | "login"
  | "forgot"
  | "sent"
  | "mfa"
  | "activate"
  | "reset"
  | "expired"
  | "suspended"
  | "denied"
  | "recovery"
  | "saved"
  | "done";
type Fields = {
  email: string;
  password: string;
  otp: string;
  recovery_code: string;
  remember_device: boolean;
};
const copy: Record<Step, [string, string, string?]> = {
  login: [
    "Selamat datang kembali",
    "Masuk untuk mengelola wilayah Anda.",
    "Masuk",
  ],
  forgot: [
    "Lupa kata sandi?",
    "Masukkan email akun pengurus. Kami akan mengirim tautan untuk mengatur ulang kata sandi.",
    "Kirim tautan",
  ],
  sent: [
    "Periksa email Anda",
    "Jika email terdaftar, tautan akan dikirim dan berlaku selama 15 menit. Periksa juga folder spam.",
  ],
  mfa: [
    "Verifikasi dua langkah",
    "Masukkan 6 angka yang sedang tampil di aplikasi autentikator Anda.",
    "Verifikasi dan masuk",
  ],
  activate: [
    "Aktivasi akun",
    "Periksa wilayah tugas Anda sebelum melanjutkan.",
    "Aktifkan akun",
  ],
  reset: [
    "Buat kata sandi baru",
    "Setelah disimpan, Anda akan keluar dari semua perangkat. Verifikasi dua langkah tetap aktif.",
    "Simpan kata sandi",
  ],
  recovery: [
    "Pulihkan verifikasi",
    "Gunakan kata sandi dan kode pemulihan sekali pakai. Kami akan mengirim petunjuk ke email terdaftar.",
    "Kirim petunjuk",
  ],
  expired: [
    "Tautan tidak berlaku",
    "Tautan sudah digunakan atau kedaluwarsa. Minta pengurus mengirim undangan baru.",
  ],
  suspended: [
    "Akses dinonaktifkan",
    "Hubungi pengurus pemberi undangan untuk memeriksa masa penugasan Anda.",
  ],
  denied: [
    "Akses dibatasi",
    "Belum ada penugasan aktif. Hubungi pengurus yang mengundang Anda.",
  ],
  saved: [
    "Simpan kode pemulihan",
    "Simpan di tempat aman dan terpisah dari ponsel. Kode ini hanya ditampilkan sekali dan digunakan jika ponsel hilang.",
  ],
  done: [
    "Kata sandi diperbarui",
    "Silakan masuk kembali dengan kata sandi baru.",
  ],
};
export function Logo() {
  return (
    <div className="brand">
      <img src="/logo.svg" alt="" width="44" height="44" />
      RukunData
    </div>
  );
}
function readLink() {
  const path = location.pathname;
  const token = location.hash.slice(1);
  const step: Step =
    path === "/aktivasi"
      ? "activate"
      : path === "/atur-ulang"
        ? "reset"
        : path === "/lupa-sandi"
          ? "forgot"
          : "login";
  return { step, token };
}
export default function Page({
  onLogin = () => {},
  notice = "",
}: {
  onLogin?: () => void;
  notice?: string;
}) {
  const [link] = useState(readLink);
  const [step, setStep] = useState<Step>(link.step);
  const [enroll, setEnroll] = useState<Enrollment>();
  const [challenge, setChallenge] = useState("");
  const [recovery, setRecovery] = useState("");
  const [visible, show] = useState(false);
  const [error, setError] = useState(notice);
  const {
    register,
    handleSubmit,
    reset,
    formState: { isSubmitting, errors },
  } = useForm<Fields>({ shouldUnregister: true });
  const [title, description, action] = copy[step];
  function go(next: Step) {
    reset();
    show(false);
    setError("");
    setStep(next);
    if (next === "login" || next === "forgot")
      history.replaceState(
        null,
        "",
        next === "login" ? "/masuk" : "/lupa-sandi",
      );
  }
  useEffect(() => {
    if (link.token) history.replaceState(null, "", location.pathname);
    if (link.step === "activate") {
      api<Enrollment>("invitations/preview", { token: link.token })
        .then(setEnroll)
        .catch((e) => {
          if (e instanceof Problem && e.status === 410) setStep("expired");
          else setError(e.message);
        });
    }
  }, [link]);
  useEffect(() => {
    document.title = title + " · RukunData";
    document.querySelector<HTMLElement>("h1")?.focus({ preventScroll: true });
  }, [title]);
  const isLogin = step === "login",
    isActivate = step === "activate",
    isRecovery = step === "recovery";
  const needEmail = isLogin || step === "forgot" || isRecovery;
  const newPassword = step === "reset" || (isActivate && !enroll?.existing);
  const needPassword = isLogin || isRecovery || step === "reset" || isActivate;
  const needOtp = step === "mfa" || isActivate;
  async function submit(f: Fields) {
    setError("");
    try {
      if (isLogin) {
        const s = await api<Session>("sessions", {
          email: f.email.trim(),
          password: f.password,
        });
        setChallenge(s.challenge_id);
        go("mfa");
      } else if (step === "mfa") {
        await api("sessions/mfa", {
          challenge_id: challenge,
          otp: f.otp,
          remember_device: f.remember_device,
        });
        onLogin();
      } else if (step === "forgot") {
        await api("password/request", { email: f.email.trim() });
        go("sent");
      } else if (step === "reset") {
        await api("password/reset", {
          password: f.password,
          token: link.token,
        });
        go("done");
      } else if (isRecovery) {
        await api("mfa/recover", {
          email: f.email.trim(),
          password: f.password,
          recovery_code: f.recovery_code,
        });
        go("sent");
      } else if (isActivate) {
        const result = await api<Session>("invitations/accept", {
          token: link.token,
          password: f.password,
          mfa_enrollment: f.otp,
        });
        if (result.recovery_code) {
          setRecovery(result.recovery_code);
          go("saved");
        } else {
          go("login");
          setError("Penugasan aktif. Silakan masuk.");
        }
      }
    } catch (e) {
      if (e instanceof Problem) {
        if (e.status === 410) {
          go("expired");
          return;
        }
        if (e.code === "SUSPENDED") {
          go("suspended");
          return;
        }
        if (e.code === "NO_ACCESS") {
          go("denied");
          return;
        }
        if (e.code === "CHALLENGE_EXPIRED") go("login");
      }
      setError((e as Error).message);
    }
  }
  return (
    <main className="access">
      <section className="scene" aria-label="RukunData">
        <Logo />
        <p>
          Ruang kerja
          <br />
          pengurus RT dan RW.
        </p>
        <img className="art" src="/kampung.webp" alt="" />
      </section>
      <section className="entry">
        <div className="mobile">
          <Logo />
        </div>
        <div className="formwrap">
          {["sent", "saved", "done"].includes(step) && (
            <CircleCheck size={42} className="text-primary mb-5" />
          )}
          <h1 tabIndex={-1}>
            {isActivate && enroll?.kind === "recover"
              ? "Atur ulang verifikasi"
              : title}
          </h1>
          <p className="subtitle">
            {isActivate && enroll?.kind === "recover"
              ? "Buat kata sandi baru dan kaitkan aplikasi autentikator di ponsel Anda."
              : step === "expired" && link.step === "reset"
                ? "Tautan sudah kedaluwarsa atau pernah dipakai. Minta tautan baru lewat Lupa kata sandi."
                : description}
          </p>
          {enroll && isActivate && (
            <div className="info">
              <strong>
                {enroll.role
                  ? roles[enroll.role]
                  : "Daftarkan autentikator baru"}
              </strong>
              <br />
              {enroll.role && (
                <>
                  {enroll.region}
                  <br />
                  Mulai {enroll.start_on}
                  {enroll.end_on && " sampai sebelum " + enroll.end_on}
                </>
              )}
              {enroll.existing && (
                <p>
                  Gunakan kata sandi dan autentikator akun Anda yang sudah
                  aktif.
                </p>
              )}
            </div>
          )}
          {isActivate && !enroll && !error && (
            <p role="status">Memeriksa undangan…</p>
          )}
          {step === "saved" && <code className="secret">{recovery}</code>}
          {action && (!isActivate || enroll) && (
            <form onSubmit={handleSubmit(submit)} noValidate>
              {needEmail && (
                <div>
                  <label htmlFor="email">Alamat email</label>
                  <div className="field">
                    <Mail />
                    <input
                      id="email"
                      type="email"
                      autoComplete="username"
                      placeholder="nama@contoh.id"
                      aria-invalid={!!errors.email}
                      aria-describedby="email-error"
                      {...register("email", {
                        validate: (v) =>
                          z.email().safeParse(v.trim()).success ||
                          "Masukkan alamat email yang valid.",
                      })}
                    />
                  </div>
                  <small id="email-error">{errors.email?.message}</small>
                </div>
              )}
              {needPassword && (
                <div>
                  <div className="between">
                    <label htmlFor="pass">
                      {newPassword ? "Kata sandi baru" : "Kata sandi"}
                    </label>
                    {isLogin && (
                      <Button
                        variant="link"
                        className="text-sm"
                        onClick={() => go("forgot")}
                      >
                        Lupa kata sandi?
                      </Button>
                    )}
                  </div>
                  <div className="field">
                    <LockKeyhole />
                    <input
                      id="pass"
                      type={visible ? "text" : "password"}
                      autoComplete={
                        newPassword ? "new-password" : "current-password"
                      }
                      placeholder={
                        newPassword
                          ? "Minimal 12 karakter"
                          : "Masukkan kata sandi"
                      }
                      aria-invalid={!!errors.password}
                      aria-describedby="pass-error"
                      {...register("password", {
                        required: "Masukkan kata sandi.",
                        minLength: {
                          value: newPassword ? 12 : 1,
                          message: "Gunakan minimal 12 karakter.",
                        },
                      })}
                    />
                    <button
                      type="button"
                      className="eye"
                      aria-label={
                        visible
                          ? "Sembunyikan kata sandi"
                          : "Tampilkan kata sandi"
                      }
                      onClick={() => show(!visible)}
                    >
                      {visible ? <EyeOff /> : <Eye />}
                    </button>
                  </div>
                  <small id="pass-error">{errors.password?.message}</small>
                </div>
              )}
              {isRecovery && (
                <label>
                  Kode pemulihan
                  <input
                    autoComplete="off"
                    {...register("recovery_code", {
                      required: "Masukkan kode pemulihan.",
                    })}
                  />
                  <small>{errors.recovery_code?.message}</small>
                </label>
              )}
              {isActivate && enroll?.secret && (
                <div>
                  <p>
                    Di aplikasi autentikator, pindai kode ini atau masukkan
                    kunci berikut secara manual.
                  </p>
                  <img
                    className="qr"
                    src={"data:image/png;base64," + enroll.qr}
                    alt="Kode QR autentikator"
                  />
                  <code className="secret">{enroll.secret}</code>
                </div>
              )}
              {needOtp && (
                <label>
                  Kode verifikasi
                  <input
                    className="otp"
                    placeholder="000000"
                    inputMode="numeric"
                    autoComplete="one-time-code"
                    maxLength={6}
                    {...register("otp", {
                      required: "Masukkan kode.",
                      pattern: {
                        value: /^\d{6}$/,
                        message: "Gunakan 6 angka.",
                      },
                    })}
                  />
                  <small>{errors.otp?.message}</small>
                </label>
              )}
              {error && (
                <p role="alert" className="error">
                  {error}
                </p>
              )}
              {step === "mfa" && (
                <label className="remember-device">
                  <input type="checkbox" {...register("remember_device")} />
                  <span>
                    Ingat perangkat ini selama 30 hari
                    <small>Gunakan hanya di perangkat pribadi.</small>
                  </span>
                </label>
              )}
              <Button className="submit" type="submit" disabled={isSubmitting}>
                {isSubmitting ? (
                  <>
                    <LoaderCircle className="animate-spin" />
                    Memproses…
                  </>
                ) : (
                  <>
                    {isActivate && enroll?.kind === "recover"
                      ? "Simpan verifikasi"
                      : action}
                    <ArrowRight size={20} />
                  </>
                )}
              </Button>
            </form>
          )}
          {isActivate && !enroll && error && (
            <p className="error" role="alert">
              {error}
            </p>
          )}
          {step === "mfa" && (
            <Button variant="link" onClick={() => go("recovery")}>
              <KeyRound size={18} />
              Gunakan kode pemulihan
            </Button>
          )}
          {isLogin ? (
            <div className="note">
              <ShieldCheck aria-hidden="true" />
              <span>Akun disediakan oleh pengurus RT atau RW.</span>
            </div>
          ) : (
            <Button
              className="mt-5"
              variant="link"
              disabled={isSubmitting}
              onClick={() => {
                setRecovery("");
                go("login");
              }}
            >
              <ArrowLeft size={18} />
              {step === "saved"
                ? "Kode sudah saya simpan. Masuk"
                : "Kembali ke halaman masuk"}
            </Button>
          )}
        </div>
        <footer>© 2026 Velkira Studio</footer>
      </section>
    </main>
  );
}
