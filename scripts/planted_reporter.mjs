// The node --test reporter of planted.py: one line of JSON for each test that ended, which it names by
// its file (from the folder of the run, the same in every copy), its groups and its own name.
import { relative } from 'node:path';

export default async function* (events) {
  const open = new Map(); // file -> the names that lead to the test now running
  for await (const { type, data } of events) {
    if (type === 'test:start') {
      const names = open.get(data.file) ?? [];
      names.splice(data.nesting, Infinity, data.name);
      open.set(data.file, names);
    }
    if ((type !== 'test:pass' && type !== 'test:fail') || data.details.type === 'suite') continue;
    const { failureType, cause } = data.details.error ?? {};
    let said = null;
    if (data.todo === undefined && data.skip === undefined) {
      if (type === 'test:pass') said = 'passed';
      else if (failureType === 'testCodeFailure' && cause?.code === 'ERR_ASSERTION') said = 'said no';
    }
    const groups = (open.get(data.file) ?? []).slice(0, data.nesting);
    const test = [relative(process.cwd(), data.file ?? ''), ...groups, data.name];
    yield `${JSON.stringify([test, said])}\n`;
  }
}
