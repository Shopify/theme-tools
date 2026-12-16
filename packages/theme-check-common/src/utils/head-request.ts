import http from 'node:http';
import https from 'node:https';

/**
 * Issues a `HEAD` request to `target` using Node's `node:http` or `node:https` module, preserving
 * `http.globalAgent`/`https.globalAgent` by default and applying `agentOption` when supplied.
 * Does not follow redirects.
 */
export function headContentLength(
  target: string,
  agentOption?: (url: { protocol: string | null }) => unknown,
): Promise<number> {
  const parsed = new URL(target);
  const transport = parsed.protocol === 'http:' ? http : https;

  return new Promise((resolve) => {
    let settled = false;
    const finish = (size: number) => {
      if (settled) return;
      settled = true;
      resolve(size);
    };

    try {
      const requestOptions: http.RequestOptions = {
        method: 'HEAD',
        headers: {
          Accept: '*/*',
          'Accept-Encoding': 'gzip,deflate',
        },
      };
      if (agentOption != null) {
        const resolvedAgent = typeof agentOption === 'function' ? agentOption(parsed) : agentOption;
        requestOptions.agent = (resolvedAgent ?? undefined) as http.Agent | boolean | undefined;
      }
      const req = transport.request(parsed.href, requestOptions, (res) => {
        res.on('error', () => finish(0));
        res.resume();

        const status = res.statusCode ?? 0;
        if (status < 200 || status >= 300) {
          finish(0);
          return;
        }

        const header = res.headers['content-length'];
        const fileSize = Array.isArray(header) ? header.join(', ') : header;
        if (fileSize === undefined) {
          finish(0);
          return;
        }
        finish(parseFloat(fileSize));
      });

      req.on('error', () => finish(0));
      req.end();
    } catch {
      finish(0);
    }
  });
}
