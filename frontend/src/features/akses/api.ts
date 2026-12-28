export class Problem extends Error {
  constructor(
    readonly code: string,
    message: string,
    readonly status: number,
  ) {
    super(message);
  }
}
let csrf = "";
export async function api<T>(
  path: string,
  body?: unknown,
  method = body === undefined ? "GET" : "POST",
  version?: number,
): Promise<T> {
  const headers = new Headers();
  if (method !== "GET") {
    headers.set("Content-Type", "application/json");
    headers.set("Idempotency-Key", crypto.randomUUID());
    if (csrf) headers.set("X-CSRF-Token", csrf);
    if (version) headers.set("If-Match", '"' + version + '"');
  }
  let response: Response;
  try {
    response = await fetch("/api/v1/" + path, {
      method,
      headers,
      body: body === undefined ? undefined : JSON.stringify(body),
      credentials: "same-origin",
      cache: "no-store",
      signal: AbortSignal.timeout(20000),
    });
  } catch {
    throw new Error(
      "Koneksi terputus. Periksa jaringan dan muat ulang untuk memeriksa status.",
    );
  }
  const result = await response.json().catch(() => null);
  if (!response.ok || !result)
    throw new Problem(
      result?.code ?? "OFFLINE",
      result?.message ?? "Layanan belum tersedia. Coba lagi sebentar lagi.",
      response.status,
    );
  window.dispatchEvent(new Event("rd:activity"));
  csrf = response.headers.get("X-CSRF-Token") ?? csrf;
  return result;
}
export const roles = {
  super_admin: "Super Admin Velkira",
  admin_rw: "Admin RW",
  ketua_rt: "Ketua RT",
  sekretaris: "Sekretaris",
};
export type Role = keyof typeof roles;
export type Session = {
  status: string;
  challenge_id: string;
  recovery_code?: string;
};
export type Enrollment = {
  role: Role | null;
  kind: string;
  start_on: string;
  region: string;
  end_on?: string;
  secret?: string;
  qr?: string;
  existing: boolean;
};
