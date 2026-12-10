import { onTaskFinished } from "../../api/events";
import {
  querySavedSeedMap,
  querySeedMap,
  type SeedMapQueryArgs,
  type SeedSavedMapQueryArgs,
} from "../../api/seed";
import { taskCancel } from "../../api/task";
import type { SeedMapResult } from "../../bindings/SeedMapResult";
import type { SeedSavedTileResult } from "../../bindings/SeedSavedTileResult";
import type { TaskFinished } from "../../bindings/TaskFinished";
import { useTasksStore } from "../../stores/tasks";

export interface StreamBackend<TArgs, TMsg> {
  listen: typeof onTaskFinished;
  cancel: typeof taskCancel;
  start: (args: TArgs, apply: (m: TMsg) => void) => Promise<{ task_id: string }>;
}

const backend: StreamBackend<SeedMapQueryArgs, SeedMapResult> = {
  listen: onTaskFinished,
  cancel: taskCancel,
  start: async (args, apply) => ({
    task_id: await useTasksStore().start({
      kind: "seed_map",
      label: null,
      transient: true,
      start: () => querySeedMap(args, apply),
    }),
  }),
};

const savedBackend: StreamBackend<SeedSavedMapQueryArgs, SeedSavedTileResult> = {
  listen: onTaskFinished,
  cancel: taskCancel,
  start: async (args, apply) => ({
    task_id: await useTasksStore().start({
      kind: "seed_saved_map",
      label: null,
      transient: true,
      start: () => querySavedSeedMap(args, apply),
    }),
  }),
};

function runStream<TArgs, TMsg>(
  args: TArgs,
  expectedCount: number,
  signal: AbortSignal,
  apply: (m: TMsg) => void,
  api: StreamBackend<TArgs, TMsg>,
): Promise<void> {
  return new Promise((resolve, reject) => {
    let id: string | undefined,
      off: (() => void) | undefined,
      done = false,
      success = false;
    let remaining = expectedCount;
    const early = new Map<string, TaskFinished>();
    const cancel = (task_id: string) => void api.cancel({ task_id }).catch(() => {});
    const settle = (err?: unknown) => {
      if (done) return;
      done = true;
      off?.();
      early.clear();
      signal.removeEventListener("abort", abort);
      if (err === undefined) resolve();
      else reject(err);
    };
    const abort = () => {
      if (id) cancel(id);
      settle();
    };
    const check = () => {
      if (success && remaining === 0) settle();
    };
    const finished = (m: TaskFinished) => {
      if (done) return;
      if (!id) {
        early.set(m.task_id, m);
        return;
      }
      if (m.task_id !== id) return;
      if (m.state !== "succeeded") {
        settle(m.error ?? { code: "COMMON_CANCELLED", params: {}, detail: null });
        return;
      }
      success = true;
      check();
    };
    if (signal.aborted) {
      settle();
      return;
    }
    signal.addEventListener("abort", abort, { once: true });
    void (async () => {
      const stop = await api.listen(finished);
      if (done) {
        stop();
        return;
      }
      off = stop;
      const reply = await api.start(args, (m) => {
        if (done || remaining <= 0) return;
        try {
          apply(m);
          remaining--;
          check();
        } catch (e) {
          if (id) cancel(id);
          settle(e);
        }
      });
      id = reply.task_id;
      if (done) {
        cancel(id);
        return;
      }
      const m = early.get(id);
      early.clear();
      if (m) finished(m);
    })().catch(settle);
  });
}

/** A query completes only after both the requested messages and its success event.
 * The invoke reply, channel and task events are independent transports. */
export function runQuery(
  args: SeedMapQueryArgs,
  signal: AbortSignal,
  apply: (m: SeedMapResult) => void,
  api = backend,
): Promise<void> {
  return runStream(
    args,
    args.query.type === "tiles" ? args.query.tiles.length : 1,
    signal,
    apply,
    api,
  );
}

/** Stream 2D saved-world surface tiles with the same task/channel lifecycle. */
export function runSavedQuery(
  args: SeedSavedMapQueryArgs,
  signal: AbortSignal,
  apply: (m: SeedSavedTileResult) => void,
  api = savedBackend,
): Promise<void> {
  return runStream(args, args.tiles.length, signal, apply, api);
}
