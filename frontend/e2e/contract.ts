import { readFileSync } from "node:fs";
import { Ajv2020 } from "ajv/dist/2020.js";
import addFormats from "ajv-formats";
import type { Page } from "@playwright/test";
const api = JSON.parse(readFileSync("../api/openapi.json", "utf8"));
const ajv = new Ajv2020({ strict: false });
addFormats(ajv);
export function watch(page: Page) {
  const validations: Promise<void>[] = [];
  const errors: string[] = [];
  const seen = new Set<string>();
  page.on("response", (res) => {
    const url = new URL(res.url());
    if (!url.pathname.startsWith("/api/v1/")) return;
    const path = url.pathname
      .slice(7)
      .replace(/[0-9a-f]{8}-[0-9a-f-]{27}/g, "{id}");
    const method = res.request().method().toLowerCase();
    const op = api.paths[path]?.[method];
    validations.push(
      (async () => {
        if (!op?.["x-local"]) {
          errors.push("Operasi belum terdaftar " + path);
          return;
        }
        const response =
          op.responses[res.status()]?.content?.["application/json"]?.schema;
        if (!response || res.headers()["cache-control"] !== "no-store") {
          errors.push("Respons " + path);
          return;
        }
        function valid(schema: object, data: unknown) {
          const check = ajv.compile({ components: api.components, ...schema });
          if (!check(data))
            errors.push(
              path +
                " " +
                check.errors
                  ?.map((e) => e.instancePath + " " + e.keyword)
                  .join(","),
            );
        }
        if (op.requestBody)
          valid(
            op.requestBody.content["application/json"].schema,
            res.request().postDataJSON(),
          );
        valid(response, await res.json());
        seen.add(method + path);
      })().catch(() => {
        errors.push("Gagal validasi " + path);
      }),
    );
  });
  return async () => {
    await Promise.all(validations);
    if (errors.length) throw Error(errors.join(", "));
    if (seen.size < 7) throw Error("Terlalu sedikit operasi API yang diuji");
  };
}
