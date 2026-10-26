// @earendil-works/pi-durable/testing (packages/durable/src/testing/index.ts). The conformance cases
// are pi_durable::testing's (src/dispatch/testing.rs `testing.*`); these drivers register them with
// the caller's Vitest/Jest-compatible runner and run each against the caller's provider.

import { call, callAsync, ref } from "pi-durable:bridge";
import { describeEnv } from "pi-durable:internal/env/port";

/** Adapts a Vitest/Jest-compatible `expect` function without importing either runner. */
export function createExpectAssertions(expect) {
  const result = (actual, message) => expect(actual, message);
  return {
    ok(value, message) {
      result(value, message).toBeTruthy();
    },
    strictEqual(actual, expected) {
      result(actual).toBe(expected);
    },
    deepEqual(actual, expected) {
      result(actual).toEqual(expected);
    },
    partialDeepEqual(actual, expected) {
      result(actual).toMatchObject(expected);
    },
    greaterThan(actual, expected) {
      result(actual).toBeGreaterThan(expected);
    },
    async rejects(operation, messageIncludes) {
      await result(operation).rejects.toThrow(messageIncludes);
    },
  };
}

const port = {
  provide(withEnv, pending) {
    return withEnv((env) => callAsync("testing.envUse", pending, describeEnv(env)));
  },
};

function envOptions(options) {
  return {
    ...(options.shell === undefined ? {} : { shell: [...options.shell] }),
    ...(options.symlinks === undefined ? {} : { symlinks: options.symlinks }),
    ...(options.listFiles === undefined ? {} : { listFiles: options.listFiles }),
  };
}

/**
 * Creates runner-independent cases for an `ExecutionEnv`. `withEnv` must call and await its callback exactly once per
 * case with an environment whose `cwd` is a fresh, empty, writable directory.
 */
export function createEnvConformance(options) {
  const wire = envOptions(options);
  return call("testing.envCases", wire).map((entry, index) => ({
    name: entry.name,
    ...(entry.timeoutMs === undefined ? {} : { timeoutMs: entry.timeoutMs }),
    run: () => callAsync("testing.envRun", index, wire, ref(port), ref(options.withEnv)),
  }));
}

/** Registers the runner-independent `ExecutionEnv` cases with a Vitest/Jest-compatible test runner. */
export function registerEnvConformance(runner, name, withEnv, options = {}) {
  const cases = createEnvConformance({ ...options, assertions: createExpectAssertions(runner.expect), withEnv });
  runner.describe(name, () => {
    for (const testCase of cases) runner.it(testCase.name, testCase.run, testCase.timeoutMs);
  });
}
