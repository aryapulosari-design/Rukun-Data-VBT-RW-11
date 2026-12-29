import { readFileSync } from "node:fs";
import { Ajv2020 } from "ajv/dist/2020.js";
import addFormats from "ajv-formats";
import type { Page } from "@playwright/test";
const api = JSON.parse(readFileSync("../api/openapi.json", "utf8"));
const ajv = new Ajv2020({ strict: false });
addFormats(ajv);
export async function watch(page: Page) {
  const errors: string[] = [];
  const seen = new Set<string>();
  // Validate the real response before the browser can discard it on navigation.
  await page.route("**/api/v1/**", async (route) => {
    const req = route.request();
    const res = await route.fetch({ maxRedirects: 0 });
    const url = new URL(res.url());
    const path = url.pathname
      .slice(7)
      .replace(/[0-9a-f]{8}-[0-9a-f-]{27}/g, "{id}");
    const method = req.method().toLowerCase();
    const op = api.paths[path]?.[method];
    try {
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
      const body = await res.json();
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
          req.postDataJSON(),
        );
      valid(response, body);
      seen.add(method + path);
    } catch {
      errors.push(
        "Gagal validasi " + method + " " + path + " HTTP " + res.status(),
      );
    } finally {
      await route.fulfill({ response: res });
      await res.dispose();
    }
  });
  return () => {
    if (errors.length) throw Error(errors.join(", "));
    if (seen.size < 7) throw Error("Terlalu sedikit operasi API yang diuji");
  };
}
