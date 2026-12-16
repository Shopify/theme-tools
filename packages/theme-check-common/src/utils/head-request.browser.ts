/**
 * Browser implementation of `headContentLength` using `globalThis.fetch`.
 * Fails closed (returns 0) if a Node HTTP agent option is supplied, since `fetch` cannot apply it.
 */
export async function headContentLength(
  target: string,
  agentOption?: (url: { protocol: string | null }) => unknown,
): Promise<number> {
  if (agentOption != null) {
    return 0;
  }

  try {
    const response = await globalThis.fetch(target, { method: 'HEAD', redirect: 'manual' });

    if (!response.ok) {
      throw new Error(`HTTP error! status: ${response.status}`);
    }

    const fileSize = response.headers.get('Content-Length');
    if (fileSize === null) return 0;
    return parseFloat(fileSize);
  } catch {
    return 0;
  }
}
