// The node --test reporter of planted.py: one line of JSON for each test that ended, which it names by
// the file of its outermost group (from the folder of the run, the same in every copy), its groups and
// its own name. A helper may register a test: the group around the call keeps the test file.
import { relative } from 'node:path';

export default async function* (events) {
  const open = []; // by nesting, what leads to the test now running: one file at a time reports
  for await (const { type, data } of events) {
    if (type === 'test:start') {
      open.splice(data.nesting, Infinity, data);
    }
    if ((type !== 'test:pass' && type !== 'test:fail') || data.details.type === 'suite') continue;
    const { failureType, cause } = data.details.error ?? {};
    let said = null;
    if (data.todo === undefined && data.skip === undefined) {
      if (type === 'test:pass') said = 'passed';
      else if (failureType === 'testCodeFailure' && cause?.code === 'ERR_ASSERTION') said = 'said no';
    }
    const groups = open.slice(0, data.nesting);
    const test = [relative(process.cwd(), (groups[0] ?? data).file ?? ''), ...groups.map((g) => g.name), data.name];
    yield `${JSON.stringify([test, said])}\n`;
  }
}
