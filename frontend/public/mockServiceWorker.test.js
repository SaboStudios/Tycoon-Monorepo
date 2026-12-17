import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';
import vm from 'node:vm';

const __dirname = dirname(fileURLToPath(import.meta.url));
const workerSource = readFileSync(join(__dirname, 'mockServiceWorker.js'), 'utf8');

function loadResolveMainClient() {
  const sandbox = {
    self: {},
    clients: { matchAll: () => Promise.resolve([]) },
    console,
  };
  vm.createContext(sandbox);
  vm.runInContext(workerSource, sandbox);
  return sandbox.resolveMainClient;
}

describe('resolveMainClient', () => {
  it('resolves the client that registered the worker, not the request-issuing client', async () => {
    const resolveMainClient = loadResolveMainClient();
    const registeringClient = { id: 'registering-client', frameType: 'top-level' };
    const requestingClient = { id: 'requesting-client', frameType: 'nested' };

    const event = {
      clientId: requestingClient.id,
      resultingClientId: requestingClient.id,
    };

    const originalMatchAll = self.clients.matchAll;
    self.clients.matchAll = () => Promise.resolve([registeringClient, requestingClient]);

    try {
      const resolved = await resolveMainClient(event);
      expect(resolved).toBe(registeringClient);
      expect(resolved).not.toBe(requestingClient);
    } finally {
      self.clients.matchAll = originalMatchAll;
    }
  });

  it('returns undefined when no main client can be resolved', async () => {
    const resolveMainClient = loadResolveMainClient();
    const event = { clientId: 'missing-client', resultingClientId: 'missing-client' };

    const originalMatchAll = self.clients.matchAll;
    self.clients.matchAll = () => Promise.resolve([]);

    try {
      const resolved = await resolveMainClient(event);
      expect(resolved).toBeUndefined();
    } finally {
      self.clients.matchAll = originalMatchAll;
    }
  });
});
