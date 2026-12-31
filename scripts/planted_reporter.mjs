// The node --test reporter of planted.py: one line of JSON for each test that ended.
export default async function* (events) {
  for await (const { type, data } of events) {
    if ((type !== 'test:pass' && type !== 'test:fail') || data.details.type === 'suite') continue;
    const { failureType, cause } = data.details.error ?? {};
    let said = null;
    if (data.todo === undefined && data.skip === undefined) {
      if (type === 'test:pass') said = 'passed';
      else if (failureType === 'testCodeFailure' && cause?.code === 'ERR_ASSERTION') said = 'said no';
    }
    yield `${JSON.stringify([data.name, said])}\n`;
  }
}
