import assert from "node:assert/strict";
import { posix, win32 } from "node:path";
import { test } from "node:test";
import { fileFor } from "./browser/serve.ts";

test("the test server serves the root and folders, on Windows paths too", () => {
  assert.equal(fileFor("/d", "/", posix), "/d/index.html");
  assert.equal(fileFor("C:\\d", "/", win32), "C:\\d\\index.html");
  assert.equal(fileFor("C:\\d", "/a/?x=1", win32), "C:\\d\\a\\index.html");
  assert.equal(fileFor("C:\\d", "/assets/x.js", win32), "C:\\d\\assets\\x.js");
  assert.equal(fileFor("C:\\d", "/../../secret", win32), "C:\\d\\secret");
});
