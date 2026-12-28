import { useState, useEffect, lazy, Suspense } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { Button } from "./components/ui/button";
import Page, { Logo } from "./features/akses/Page";
import { api, Problem, roles, type Role } from "./features/akses/api";
const Dashboard = lazy(() => import("./features/akses/Dashboard"));
type Context = { id: string; role: Role; region: string };
type Current = { name: string; active: string | null; contexts: Context[] };
export default function App() {
  const [signed, setSigned] = useState(
    !["/masuk", "/lupa-sandi", "/aktivasi", "/atur-ulang"].includes(
      location.pathname,
    ),
  );
  const [notice, setNotice] = useState("");
  const [choosing, choose] = useState(false);
  const cache = useQueryClient();
  const { data, error, refetch } = useQuery({
    queryKey: ["session"],
    queryFn: () => api<Current>("sessions/current"),
    enabled: signed,
  });
  function leave(message = "") {
    cache.clear();
    setSigned(false);
    choose(false);
    setNotice(message);
    history.replaceState(null, "", "/masuk");
  }
  useEffect(() => {
    if (!signed) return;
    if (error instanceof Problem && error.status === 401) {
      leave(
        location.pathname === "/"
          ? ""
          : "Sesi berakhir. Silakan masuk kembali.",
      );
      return;
    }
    if (!data) return;
    const onBack = (e: PageTransitionEvent) => {
      if (e.persisted) location.reload();
    };
    let timer: number;
    const restart = () => {
      clearTimeout(timer);
      timer = window.setTimeout(
        () => leave("Sesi berakhir setelah 30 menit. Silakan masuk kembali."),
        30 * 60 * 1000,
      );
    };
    restart();
    window.addEventListener("rd:activity", restart);
    window.addEventListener("pageshow", onBack);
    return () => {
      clearTimeout(timer);
      window.removeEventListener("rd:activity", restart);
      window.removeEventListener("pageshow", onBack);
    };
  }, [signed, error, data]);
  if (!signed)
    return (
      <Page
        notice={notice}
        onLogin={() => {
          setNotice("");
          setSigned(true);
        }}
      />
    );
  if (!data)
    return (
      <main className="center" role="status">
        {error ? (
          <>
            <p>Layanan tidak dapat dihubungi.</p>
            <Button onClick={() => refetch()}>Coba lagi</Button>
          </>
        ) : (
          <p>Memeriksa sesi…</p>
        )}
      </main>
    );
  const ctx = data.contexts.find((c) => c.id === data.active);
  async function logout(all = false) {
    await api(all ? "sessions" : "sessions/current", undefined, "DELETE");
    leave();
  }
  if (!ctx || choosing)
    return (
      <main className="center">
        <Logo />
        <h1>Pilih wilayah tugas</h1>
        {data.contexts.length === 0 && (
          <p>Belum ada penugasan aktif. Hubungi pemberi undangan Anda.</p>
        )}
        {data.contexts.map((c) => (
          <Button
            variant="outline"
            key={c.id}
            onClick={async () => {
              try {
                await api("sessions/context", { assignment_id: c.id });
                cache.removeQueries({ queryKey: ["dashboard"] });
                await refetch();
                choose(false);
              } catch {
                leave("Penugasan berubah. Silakan masuk kembali.");
              }
            }}
          >
            {roles[c.role]} · {c.region}
          </Button>
        ))}
        <Button
          variant="link"
          onClick={() =>
            logout().catch(() => leave("Gagal mencabut sesi. Periksa koneksi."))
          }
        >
          Keluar
        </Button>
      </main>
    );
  return (
    <Suspense
      fallback={
        <p className="center" role="status">
          Memuat beranda…
        </p>
      }
    >
      <Dashboard
        key={ctx.id}
        ctx={ctx}
        name={data.name}
        onExpire={() =>
          leave("Sesi berakhir atau izin berubah. Silakan masuk kembali.")
        }
        onSwitch={data.contexts.length > 1 ? () => choose(true) : undefined}
        logout={logout}
      />
    </Suspense>
  );
}
