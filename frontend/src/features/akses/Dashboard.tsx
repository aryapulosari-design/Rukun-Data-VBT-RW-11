import { useEffect, useState, type FormEvent } from "react";
import { useQuery } from "@tanstack/react-query";
import * as Dialog from "@radix-ui/react-dialog";
import {
  House,
  MapPinned,
  Users,
  CircleUserRound,
  ShieldCheck,
  LogOut,
  Plus,
  X,
  Building2,
  ArrowRight,
  UserPlus,
  CircleCheck,
  Clock3,
  MapPin,
  KeyRound,
  Search,
} from "lucide-react";
import { api, Problem, roles, type Role } from "./api";
import { Logo } from "./Page";
import { Button } from "../../components/ui/button";
import {
  getCoreRowModel,
  getPaginationRowModel,
  useReactTable,
} from "@tanstack/react-table";

type Context = { id: string; role: Role; region: string };
type Person = {
  id: string;
  user_id: string;
  own?: boolean;
  version: number;
  name: string;
  role: Role;
  rw_id: string;
  rt_id: string | null;
  active: boolean;
  suspended: boolean;
  expired?: boolean;
  start_on: string;
  end_on: string | null;
};
type Grant = {
  id: string;
  version: number;
  permission: string;
  reason: string;
  name: string;
  own: boolean;
  state: string;
  expires_at: string;
};
type Data = {
  rws: { id: string; name: string; number: string }[];
  rts: {
    id: string;
    data: { rw_id: string; number: string; start_on: string };
  }[];
  people?: Person[];
  invites?: Person[];
  grants: Grant[];
  events?: { time: string; action: string; outcome: string }[];
};
type Props = {
  ctx: Context;
  name: string;
  expiresAt: number | null;
  onExpire: () => void;
  onSwitch?: () => void;
  logout: (all?: boolean) => Promise<void>;
};
const verbs = {
  rw: "Tambah RW",
  rt: "Tambah RT",
  invite: "Undang pengurus",
  revoke: "Batalkan undangan",
  resend: "Kirim ulang",
  suspend: "Nonaktifkan",
  reactivate: "Aktifkan kembali",
  replace: "Ganti ketua",
  grant: "Ajukan izin",
  approve: "Setujui",
  reject: "Tolak",
  cancel: "Cabut izin",
  logout: "Keluar dari semua perangkat",
};
type Verb = keyof typeof verbs;
type Action = { verb: Verb; person?: Person; grant?: Grant; rw?: string };
const sections = {
  home: ["Beranda", House],
  area: ["Wilayah", MapPinned],
  team: ["Pengurus", Users],
  access: ["Izin", ShieldCheck],
  profile: ["Akun", CircleUserRound],
} as const;
type Tab = keyof typeof sections;
const today = () =>
  new Date(Date.now() + 7 * 3600000).toISOString().slice(0, 10);
const date = (x: string) =>
  new Date(x).toLocaleDateString("id-ID", {
    day: "numeric",
    month: "short",
    year: "numeric",
    timeZone: "Asia/Jakarta",
  });
const permission = (p: string) =>
  p === "import.prepare" ? "Menyiapkan impor" : "Menulis draf warga";
const activities: Record<string, string> = {
  rws: "RW ditambahkan",
  rts: "RT ditambahkan",
  invitations: "Undangan dibuat",
  invite: "Undangan diterima",
  bootstrap: "Admin platform diaktifkan",
  reset: "Kata sandi diubah",
  recover: "Verifikasi dipulihkan",
  grants: "Izin diajukan",
  decision: "Izin ditinjau",
  replace: "Ketua diganti",
  reactivate: "Pengurus diaktifkan kembali",
  suspend: "Pengurus dinonaktifkan",
  resend: "Undangan dikirim ulang",
  revoke: "Undangan dibatalkan",
  login: "Verifikasi masuk berhasil",
  switch: "Penugasan aktif diganti",
  logout: "Sesi diakhiri",
  logout_all: "Semua sesi diakhiri",
};
export default function Dashboard({
  ctx,
  name,
  expiresAt,
  onExpire,
  onSwitch,
  logout,
}: Props) {
  const platform = ctx.role === "super_admin",
    admin = ctx.role === "admin_rw",
    manages = platform || admin,
    secretary = ctx.role === "sekretaris";
  const [tab, setTab] = useState<Tab>(() => {
    const match = (Object.keys(sections) as Tab[]).find(
      (t) => sections[t][0].toLowerCase() === location.pathname.slice(1),
    );
    return match === "profile" ||
      (manages && (match === "team" || match === "area")) ||
      ((admin || secretary) && match === "access")
      ? match
      : "home";
  });
  const [action, open] = useState<Action>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [message, setMessage] = useState("");
  const {
    data,
    error: problem,
    refetch,
    isFetching,
  } = useQuery({
    queryKey: ["dashboard", ctx.id],
    queryFn: async () => (await api<{ data: Data }>("dashboard")).data,
  });
  const tabs: Tab[] = [
    "home",
    ...(manages ? (["area", "team"] as const) : []),
    ...(admin || secretary ? (["access"] as const) : []),
    "profile",
  ];
  useEffect(() => {
    if (problem instanceof Problem && [401, 403].includes(problem.status))
      onExpire();
  }, [problem, onExpire]);
  useEffect(() => {
    document.title = sections[tab][0] + " · RukunData";
    history.replaceState(
      null,
      "",
      tab === "home"
        ? platform
          ? "/platform"
          : admin
            ? "/rw"
            : "/rt"
        : "/" + sections[tab][0].toLowerCase(),
    );
    window.scrollTo(0, 0);
  }, [tab, admin, platform]);
  useEffect(() => {
    if (!message) return;
    const timer = setTimeout(() => setMessage(""), 5000);
    return () => clearTimeout(timer);
  }, [message]);
  async function run(job: () => Promise<void>) {
    setBusy(true);
    setError("");
    try {
      await job();
    } catch (e) {
      if (e instanceof Problem && e.status === 401) onExpire();
      else setError((e as Error).message);
    } finally {
      setBusy(false);
    }
  }
  function prompt(a: Action) {
    setError("");
    open(a);
  }
  function navigate(t: Tab) {
    setTab(t);
    setError("");
  }
  if (!data)
    return (
      <main className="center" role="status">
        {problem ? (
          <>
            <p>{problem.message}</p>
            <Button onClick={() => refetch()}>Muat ulang</Button>
          </>
        ) : (
          <p>Memuat wilayah…</p>
        )}
      </main>
    );
  const { rws, rts, people = [], invites = [], grants = [] } = data;
  const rwName = (id: string) => {
    const r = rws.find((r) => r.id === id);
    return r ? "RW " + r.number + " · " + r.name : "Wilayah tidak tersedia";
  };
  const rtName = (id: string | null) =>
    id ? "RT " + rts.find((r) => r.id === id)?.data.number : "";
  const areaName = (p: Person) =>
    [rtName(p.rt_id), rwName(p.rw_id)].filter(Boolean).join(" · ");
  const total = new Set(people.filter((p) => p.active).map((p) => p.user_id))
    .size;
  const mainTitle =
    tab === "home"
      ? platform
        ? "Ringkasan platform"
        : ctx.region
      : sections[tab][0];
  const inviteButton = (
    <Button onClick={() => prompt({ verb: "invite" })}>
      <UserPlus size={19} />
      Undang pengurus
    </Button>
  );
  const addButton = platform ? (
    <Button onClick={() => prompt({ verb: "rw" })}>
      <Plus size={20} />
      Tambah RW
    </Button>
  ) : (
    <Button onClick={() => prompt({ verb: "rt" })}>
      <Plus size={20} />
      Tambah RT
    </Button>
  );
  async function send(e: FormEvent<HTMLFormElement>) {
    e.preventDefault();
    if (!action || busy) return;
    const values = Object.fromEntries(new FormData(e.currentTarget)) as Record<
      string,
      string
    >;
    const { verb, person, grant } = action;
    await run(async () => {
      if (verb === "logout") {
        await logout(true);
        return;
      }
      const path = person
        ? (verb === "resend" || verb === "revoke"
            ? "invitations"
            : "assignments") +
          "/" +
          person.id +
          "/" +
          verb
        : grant
          ? "grants/" + grant.id + "/decision"
          : (
              {
                rw: "rws",
                rt: "rts",
                invite: "invitations",
                grant: "grants",
              } as Record<string, string>
            )[verb];
      if (grant) values.decision = verb === "cancel" ? "revoke" : verb;
      if (verb === "grant")
        values.expires_at = new Date(Date.now() + 7 * 86400000).toISOString();
      if (!values.end_on) delete values.end_on;
      if (!values.end_number) delete values.end_number;
      const result = await api<{ data: { count?: number } }>(
        path,
        values,
        "POST",
        person?.version ?? grant?.version,
      );
      open(undefined);
      setMessage(
        verb === "rt"
          ? result.data.count + " RT berhasil ditambahkan."
          : verb === "invite"
            ? "Undangan dibuat. Tautan berlaku selama 24 jam."
            : verb === "resend"
              ? "Undangan baru dibuat. Tautan lama dibatalkan."
              : "Perubahan berhasil disimpan.",
      );
      await refetch();
    });
  }
  return (
    <div className="shell">
      <aside>
        <Logo />
        <nav aria-label="Menu utama">
          {tabs.map((t) => {
            const [label, Icon] = sections[t];
            return (
              <button
                key={t}
                onClick={() => navigate(t)}
                aria-current={tab === t ? "page" : undefined}
              >
                <Icon />
                {label}
              </button>
            );
          })}
        </nav>
        <div className="sidefoot">
          <small>RukunData</small>
          <br />
          Velkira Studio
        </div>
      </aside>
      <div className="workspace">
        <header>
          <div className="smallbrand">
            <Logo />
          </div>
          <div className="context">
            <MapPin size={18} />
            {ctx.region}
          </div>
          <button className="user" onClick={() => navigate("profile")}>
            <span>{name.slice(0, 1)}</span>
            <div>
              {name}
              <small>{roles[ctx.role]}</small>
            </div>
          </button>
        </header>
        <main className="content">
          {message && (
            <div role="status" className="notice">
              <CircleCheck size={20} />
              {message}
            </div>
          )}
          {error && !action && (
            <div role="alert" className="error">
              {error}
            </div>
          )}
          <div className="heading">
            <div>
              <p className="eyebrow">
                {roles[ctx.role]}
                {tab !== "home" ? " · " + ctx.region : ""}
              </p>
              <h1>{mainTitle}</h1>
            </div>
            {manages &&
              (tab === "home" || tab === "area"
                ? addButton
                : tab === "team" && rws.length > 0
                  ? inviteButton
                  : null)}
          </div>
          {isFetching && <p role="status">Memperbarui data…</p>}
          {tab === "home" && manages && (
            <>
              <div className="stats">
                {(platform
                  ? ([
                      ["RW terdaftar", rws.length, Building2],
                      ["RT terdaftar", rts.length, House],
                      ["Pengurus aktif", total, Users],
                    ] as const)
                  : ([
                      ["RT terdaftar", rts.length, House],
                      ["Pengurus aktif", total, Users],
                      [
                        "Menunggu aktivasi",
                        invites.filter((i) => !i.expired).length,
                        Clock3,
                      ],
                    ] as const)
                ).map(([label, n, Icon]) => (
                  <div key={label}>
                    <Icon />
                    <div>
                      {label}
                      <strong>{n}</strong>
                    </div>
                  </div>
                ))}
              </div>
              {platform ? (
                <div className="statusline">
                  <CircleCheck size={18} />
                  API dan basis data terhubung
                </div>
              ) : (
                <p className="info">
                  Penduduk, KK, dan rumah belum didata. Jumlah akan muncul
                  setelah pendataan dimulai.
                </p>
              )}
            </>
          )}
          {tab === "home" && !manages && (
            <section className="panel">
              <h2>{secretary ? "Tugas sekretaris" : "Pendataan RT"}</h2>
              <div className="empty">
                <House />
                <h3>Belum didata</h3>
                <p>
                  {secretary
                    ? "Periksa izin yang diberikan oleh Admin RW. Anda dapat mengajukan izin sesuai tugas."
                    : "Pendataan warga, KK dan rumah sedang dikembangkan. Data wilayah dan akun Anda sudah tersedia."}
                </p>
                {secretary && (
                  <Button onClick={() => navigate("access")}>
                    Periksa izin <ArrowRight size={18} />
                  </Button>
                )}
              </div>
            </section>
          )}
          {manages && (tab === "home" || tab === "area") && (
            <section className="panel">
              <div className="between">
                <h2>{platform ? "Daftar RW" : "Daftar RT"}</h2>
                {rws.length > 0 && tab === "home" && (
                  <Button variant="link" onClick={() => navigate("team")}>
                    Kelola pengurus <ArrowRight size={16} />
                  </Button>
                )}
              </div>
              <Rows
                entries={
                  platform
                    ? rws.map((w) => ({
                        id: w.id,
                        label: rwName(w.id),
                        note:
                          rts.filter((t) => t.data.rw_id === w.id).length +
                          " RT · " +
                          people.filter((p) => p.rw_id === w.id && p.active)
                            .length +
                          " penugasan aktif",
                        actions: (
                          <>
                            <Button
                              variant="outline"
                              onClick={() => prompt({ verb: "rt", rw: w.id })}
                            >
                              Tambah RT
                            </Button>
                            <Button
                              variant="outline"
                              onClick={() =>
                                prompt({ verb: "invite", rw: w.id })
                              }
                            >
                              Undang
                            </Button>
                          </>
                        ),
                      }))
                    : rts.map((t) => ({
                        id: t.id,
                        label: "RT " + t.data.number,
                        note:
                          people.find(
                            (p) =>
                              p.rt_id === t.id &&
                              p.active &&
                              p.role === "ketua_rt",
                          )?.name ?? "Belum ada ketua aktif",
                        actions: <span>Belum didata</span>,
                      }))
                }
                empty={
                  platform
                    ? "Belum ada RW. Pilih Tambah RW untuk memulai."
                    : "Belum ada RT. Tambahkan RT pertama sebelum mengundang ketua."
                }
              />
            </section>
          )}
          {tab === "area" && platform && (
            <section className="panel">
              <h2>Daftar RT</h2>
              <Rows
                entries={rts.map((t) => ({
                  id: t.id,
                  label: "RT " + t.data.number + " · " + rwName(t.data.rw_id),
                  note: "Mulai " + date(t.data.start_on),
                }))}
                empty="Pilih Tambah RT pada RW yang sesuai."
              />
            </section>
          )}
          {tab === "home" && manages && (
            <section className="panel">
              <h2>Aktivitas terbaru</h2>
              {data.events?.map((ev, i) => (
                <div className="activity" key={i}>
                  <Clock3 size={18} />
                  {ev.outcome === "denied"
                    ? "Permintaan akses ditolak"
                    : (activities[ev.action.split("/").at(-1)!] ??
                      "Akses diperbarui")}
                  <span>
                    {new Date(ev.time).toLocaleString("id-ID", {
                      dateStyle: "medium",
                      timeStyle: "short",
                      timeZone: "Asia/Jakarta",
                    })}{" "}
                    WIB
                  </span>
                </div>
              ))}
              {!data.events?.length && (
                <p className="muted">Belum ada aktivitas di wilayah ini.</p>
              )}
            </section>
          )}
          {tab === "team" && (
            <>
              {[false, true].map((pending) => (
                <section className="panel" key={String(pending)}>
                  <h2>{pending ? "Undangan" : "Daftar pengurus"}</h2>
                  <Rows
                    entries={(pending ? invites : people).map((p) => {
                      const can = !p.own && (platform || p.role !== "admin_rw");
                      const controls: Verb[] = pending
                        ? ["resend", "revoke"]
                        : [
                            p.suspended ? "reactivate" : "suspend",
                            ...(p.role === "ketua_rt" && !p.suspended
                              ? (["replace"] as const)
                              : []),
                          ];
                      return {
                        id: p.id,
                        label: p.name + " · " + roles[p.role],
                        note:
                          areaName(p) +
                          " · " +
                          (pending
                            ? p.expired
                              ? "Kedaluwarsa"
                              : "Menunggu aktivasi"
                            : p.suspended
                              ? "Nonaktif"
                              : p.active
                                ? "Aktif"
                                : "Terjadwal") +
                          " · " +
                          date(p.start_on) +
                          (p.end_on ? " sampai sebelum " + date(p.end_on) : ""),
                        actions:
                          can &&
                          controls.map((verb) => (
                            <Button
                              key={verb}
                              variant="outline"
                              onClick={() => prompt({ verb, person: p })}
                            >
                              {verbs[verb]}
                            </Button>
                          )),
                      };
                    })}
                    empty={
                      pending
                        ? "Tidak ada undangan tertunda."
                        : rws.length
                          ? "Belum ada pengurus. Kirim undangan pertama."
                          : "Tambahkan RW terlebih dahulu."
                    }
                  />
                </section>
              ))}
            </>
          )}
          {tab === "access" && (
            <section className="panel">
              <div className="between">
                <h2>Izin tambahan</h2>
                {secretary && (
                  <Button onClick={() => prompt({ verb: "grant" })}>
                    Ajukan izin
                  </Button>
                )}
              </div>
              <p className="muted">
                Izin hanya berlaku selama masa tugas. Modul warga dan impor
                masih dalam pengembangan.
              </p>
              <Rows
                entries={grants.map((g) => ({
                  id: g.id,
                  label: g.name + " · " + permission(g.permission),
                  note:
                    g.reason +
                    " · " +
                    (
                      {
                        pending: "Menunggu",
                        approved: "Disetujui",
                        rejected: "Ditolak",
                        revoked: "Dicabut",
                      } as Record<string, string>
                    )[g.state] +
                    " · Hingga " +
                    date(g.expires_at),
                  actions:
                    admin &&
                    !g.own &&
                    (g.state === "pending"
                      ? (["approve", "reject"] as const)
                      : g.state === "approved"
                        ? (["cancel"] as const)
                        : []
                    ).map((verb) => (
                      <Button
                        key={verb}
                        variant="outline"
                        onClick={() => prompt({ verb, grant: g })}
                      >
                        {verbs[verb]}
                      </Button>
                    )),
                }))}
                empty="Belum ada pengajuan izin."
              />
            </section>
          )}
          {tab === "profile" && (
            <section className="panel stack">
              <h2>{name}</h2>
              <p>
                {roles[ctx.role]} · {ctx.region}
              </p>
              <div className="statusline">
                <KeyRound size={18} />
                Verifikasi dua langkah aktif
              </div>
              <p className="info">
                {expiresAt
                  ? "Perangkat ini diingat sampai " +
                    new Date(expiresAt).toLocaleString("id-ID", {
                      dateStyle: "long",
                      timeStyle: "short",
                      timeZone: "Asia/Jakarta",
                    }) +
                    " WIB. Pilih Keluar untuk berhenti mengingat perangkat ini."
                  : "Sesi biasa. Anda akan keluar setelah 30 menit tanpa aktivitas."}
              </p>
              {onSwitch && (
                <Button variant="outline" onClick={onSwitch}>
                  Ganti penugasan
                </Button>
              )}
              <Button
                variant="outline"
                disabled={busy}
                onClick={() => run(() => logout())}
              >
                <LogOut size={18} />
                Keluar
              </Button>
              <Button variant="link" onClick={() => prompt({ verb: "logout" })}>
                Keluar dari semua perangkat
              </Button>
            </section>
          )}
        </main>
      </div>
      {action && (
        <Form
          action={action}
          close={() => {
            open(undefined);
            setError("");
          }}
          busy={busy}
          error={error}
          data={data}
          platform={platform}
          send={send}
        />
      )}
    </div>
  );
}
type Entry = {
  id: string;
  label: string;
  note: string;
  actions?: React.ReactNode;
};
function Rows({ entries, empty }: { entries: Entry[]; empty: string }) {
  const [q, search] = useState("");
  const data = entries.filter((e) =>
    (e.label + " " + e.note).toLowerCase().includes(q.trim().toLowerCase()),
  );
  const table = useReactTable({
    data,
    columns: [{ accessorKey: "label" }],
    getCoreRowModel: getCoreRowModel(),
    getPaginationRowModel: getPaginationRowModel(),
    initialState: { pagination: { pageSize: 25 } },
    autoResetPageIndex: false,
  });
  if (!entries.length)
    return (
      <div className="empty">
        <MapPinned />
        <p>{empty}</p>
      </div>
    );
  return (
    <>
      {entries.length >= 5 && (
        <label className="search">
          <Search size={19} />
          <input
            type="search"
            aria-label="Cari dalam daftar"
            placeholder="Cari dalam daftar"
            value={q}
            onChange={(e) => {
              search(e.target.value);
              table.firstPage();
            }}
          />
        </label>
      )}
      <ul>
        {table.getRowModel().rows.map(({ original: e }) => (
          <li className="row" key={e.id}>
            <div>
              <strong>{e.label}</strong>
              <p>{e.note}</p>
            </div>
            <div className="actions">{e.actions}</div>
          </li>
        ))}
      </ul>
      {!data.length && <p>Tidak ada hasil. Periksa kata pencarian.</p>}
      {(data.length > 25 || table.getCanPreviousPage()) && (
        <div className="between">
          <Button
            variant="outline"
            disabled={!table.getCanPreviousPage()}
            onClick={() => table.previousPage()}
          >
            Sebelumnya
          </Button>
          <span>
            {table.getState().pagination.pageIndex + 1} / {table.getPageCount()}
          </span>
          <Button
            variant="outline"
            disabled={!table.getCanNextPage()}
            onClick={() => table.nextPage()}
          >
            Berikutnya
          </Button>
        </div>
      )}
    </>
  );
}
function Form({
  action,
  close,
  busy,
  error,
  data,
  platform,
  send,
}: {
  action: Action;
  close: () => void;
  busy: boolean;
  error: string;
  data: Data;
  platform: boolean;
  send: (e: FormEvent<HTMLFormElement>) => void;
}) {
  const { verb, person, grant } = action;
  const [rw, setRw] = useState(action.rw ?? data.rws[0]?.id);
  const [role, setRole] = useState(platform ? "admin_rw" : "ketua_rt");
  const rts = data.rts.filter((t) => t.data.rw_id === rw);
  const [first, setFirst] = useState("");
  const [last, setLast] = useState("");
  const start = Number(first);
  const end = Number(last || first);
  const duplicate = rts.find(
    (t) => Number(t.data.number) >= start && Number(t.data.number) <= end,
  );
  const rangeError = !first
    ? ""
    : !/^[0-9]{1,3}$/.test(first) ||
        start < 1 ||
        (last && !/^[0-9]{1,3}$/.test(last))
      ? "Masukkan nomor RT dari 1 hingga 999."
      : end < start
        ? "Nomor akhir tidak boleh lebih kecil dari nomor awal."
        : duplicate
          ? "RT " + duplicate.data.number + " sudah ada. Pilih nomor lain."
          : "";
  const options = data.people?.filter(
    (p) =>
      p.rt_id === person?.rt_id &&
      p.role === "sekretaris" &&
      p.active &&
      !p.own,
  );
  const block =
    (verb === "replace" && !options?.length) ||
    (verb === "invite" && role !== "admin_rw" && !rts.length);
  const help: Partial<Record<Verb, string>> = {
    rt: "Untuk satu RT, cukup isi nomor awal. Untuk beberapa RT, isi juga nomor akhir.",
    resend: "Tautan lama akan dibatalkan.",
    revoke: "Tautan aktivasi akan langsung berhenti berlaku.",
    suspend: "Akses dan sesi pada penugasan ini akan dihentikan.",
    reactivate: "Pengurus dapat masuk kembali selama masa tugasnya.",
    replace:
      "Pilih sekretaris aktif di RT yang sama. Akses ketua lama berakhir pada tanggal efektif.",
    logout: "Semua sesi termasuk perangkat ini akan dihentikan.",
    grant:
      "Berlaku maksimal 7 hari setelah pengajuan. Admin RW akan meninjau permintaan Anda.",
    invite: "Tautan aktivasi hanya bisa dipakai sekali dalam 24 jam.",
  };
  return (
    <Dialog.Root
      open
      onOpenChange={(v) => {
        if (!v && !busy) close();
      }}
    >
      <Dialog.Portal>
        <Dialog.Overlay className="shade" />
        <Dialog.Content className="modal">
          <div className="between">
            <Dialog.Title>{verbs[verb]}</Dialog.Title>
            <Dialog.Close asChild>
              <Button
                variant="outline"
                className="px-3"
                aria-label="Tutup"
                disabled={busy}
              >
                <X size={18} />
              </Button>
            </Dialog.Close>
          </div>
          <Dialog.Description className="muted">
            {person
              ? person.name + " · " + roles[person.role] + ". "
              : grant
                ? grant.name + " · " + permission(grant.permission) + ". "
                : ""}
            {help[verb] ?? "Periksa kembali informasi sebelum menyimpan."}
          </Dialog.Description>
          <form className="stack" onSubmit={send}>
            {verb === "rw" && (
              <>
                <label>
                  Kelurahan dan kota
                  <input
                    required
                    name="name"
                    placeholder="Contoh, Merjosari, Malang"
                  />
                </label>
                <label>
                  Kode kelurahan
                  <input
                    required
                    name="village_code"
                    placeholder="Kode unik kelurahan"
                  />
                </label>
              </>
            )}
            {(verb === "rt" || verb === "invite") && (
              <label>
                Wilayah RW
                <select
                  name="rw_id"
                  required
                  value={rw}
                  onChange={(e) => setRw(e.target.value)}
                >
                  {data.rws.map((w) => (
                    <option value={w.id} key={w.id}>
                      RW {w.number} · {w.name}
                    </option>
                  ))}
                </select>
              </label>
            )}
            {verb === "rt" && (
              <>
                <div className="grid grid-cols-2 gap-3">
                  <label>
                    Nomor awal
                    <input
                      name="number"
                      inputMode="numeric"
                      pattern="[0-9]{1,3}"
                      required
                      maxLength={3}
                      placeholder="Contoh, 01"
                      value={first}
                      onChange={(e) => setFirst(e.target.value)}
                      aria-describedby="rt-preview"
                    />
                  </label>
                  <label>
                    Nomor akhir
                    <input
                      name="end_number"
                      inputMode="numeric"
                      pattern="[0-9]{1,3}"
                      maxLength={3}
                      placeholder="Opsional"
                      value={last}
                      onChange={(e) => setLast(e.target.value)}
                      aria-describedby="rt-preview"
                    />
                  </label>
                </div>
                <p
                  id="rt-preview"
                  className={rangeError ? "error" : "info"}
                  role="status"
                >
                  {rangeError ||
                    (!first
                      ? "Contoh, 01 sampai 18 untuk membuat 18 RT."
                      : start === end
                        ? "RT " +
                          String(start).padStart(2, "0") +
                          " akan ditambahkan."
                        : end -
                          start +
                          1 +
                          " RT akan ditambahkan, dari RT " +
                          String(start).padStart(2, "0") +
                          " sampai RT " +
                          String(end).padStart(2, "0") +
                          ".")}
                </p>
              </>
            )}
            {verb === "rw" && (
              <label>
                Nomor RW
                <input
                  name="number"
                  inputMode="numeric"
                  required
                  maxLength={3}
                  pattern="[0-9]{1,3}"
                  placeholder="Contoh, 01"
                />
              </label>
            )}
            {verb === "invite" && (
              <>
                <label>
                  Nama pengurus
                  <input required name="name" autoComplete="off" />
                </label>
                <label>
                  Alamat email
                  <input
                    type="email"
                    required
                    name="email"
                    autoComplete="off"
                  />
                </label>
                <label>
                  Jabatan
                  <select
                    name="role"
                    value={role}
                    onChange={(e) => setRole(e.target.value)}
                  >
                    {platform && <option value="admin_rw">Admin RW</option>}
                    <option value="ketua_rt">Ketua RT</option>
                    <option value="sekretaris">Sekretaris</option>
                  </select>
                </label>
                {role !== "admin_rw" && (
                  <label>
                    Wilayah RT
                    <select name="rt_id" required>
                      {rts.map((t) => (
                        <option value={t.id} key={t.id}>
                          RT {t.data.number}
                        </option>
                      ))}
                    </select>
                  </label>
                )}
              </>
            )}
            {(verb === "invite" || verb === "rt") && (
              <label>
                Tanggal mulai
                <input
                  type="date"
                  name="start_on"
                  required
                  defaultValue={today()}
                />
              </label>
            )}
            {verb === "invite" && (
              <label>
                Hari pertama tidak bertugas (opsional)
                <input name="end_on" type="date" />
              </label>
            )}
            {verb === "replace" && (
              <>
                <label>
                  Pengganti
                  <select name="new_user_id" required>
                    {options?.map((p) => (
                      <option key={p.id} value={p.user_id}>
                        {p.name}
                      </option>
                    ))}
                  </select>
                </label>
                <label>
                  Tanggal efektif
                  <input
                    type="date"
                    name="effective_on"
                    min={today()}
                    defaultValue={today()}
                    required
                  />
                </label>
              </>
            )}
            {verb === "grant" && (
              <label>
                Izin
                <select name="permission">
                  <option value="registry.write">Menulis draf warga</option>
                  <option value="import.prepare">Menyiapkan impor</option>
                </select>
              </label>
            )}
            {(verb === "grant" || grant || verb === "replace") && (
              <label>
                Alasan
                <input
                  name="reason"
                  required
                  maxLength={180}
                  placeholder="Tanpa data pribadi warga"
                />
              </label>
            )}
            {block && (
              <p className="info">
                {verb === "replace"
                  ? "Belum ada pengganti lain. Undang dan aktifkan sekretaris lain di RT ini terlebih dahulu."
                  : "Tambahkan RT terlebih dahulu."}
              </p>
            )}
            {error && (
              <div className="error" role="alert">
                {error}
                <Button variant="link" onClick={() => location.reload()}>
                  Muat ulang
                </Button>
              </div>
            )}
            <div className="actions">
              <Button variant="outline" onClick={close} disabled={busy}>
                Batal
              </Button>
              {!block && (
                <Button
                  type="submit"
                  disabled={busy || (verb === "rt" && !!rangeError)}
                  variant={
                    ["suspend", "revoke", "cancel"].includes(verb)
                      ? "destructive"
                      : "default"
                  }
                >
                  {busy
                    ? "Memproses…"
                    : verb === "invite"
                      ? "Kirim undangan"
                      : verbs[verb]}
                </Button>
              )}
            </div>
          </form>
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
