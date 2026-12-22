import type { HttpRequest } from "#lib/types";

interface Review {
  scripts: { method: string; url: string; phase: string; source: string }[];
  iterations: number;
  finish: (approved: boolean) => void;
}

export const scriptTrust = $state<{ review: Review | null }>({ review: null });

// Approval belongs to the caller's immutable run snapshot. Never store it in a
// collection, where an import or Git pull could supply its own permission.
export function reviewScripts(requests: HttpRequest[], iterations = 1): Promise<boolean> {
  const scripts: Review["scripts"] = [];
  for (const req of requests) {
    for (const [phase, source] of [
      ["Pre-request", req.preRequestScript],
      ["Tests", req.testScript],
    ] as const) {
      if (source?.trim()) scripts.push({ method: req.method, url: req.url, phase, source });
    }
  }
  if (!scripts.length) return Promise.resolve(true);
  if (scriptTrust.review) return Promise.resolve(false);
  return new Promise((resolve) => {
    const finish = (approved: boolean) => {
      if (scriptTrust.review?.finish !== finish) return;
      scriptTrust.review = null;
      resolve(approved);
    };
    scriptTrust.review = { scripts, iterations, finish };
  });
}
