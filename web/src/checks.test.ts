import assert from 'node:assert/strict'
import { test } from 'node:test'
import { readChecks, readPrinted } from './checks.ts'

const STDOUT = `
running 3 tests
test rustic_checks::check_1 ... FAILED
test rustic_checks::check_0 ... ok
test rustic_checks::check_2 ... FAILED

failures:

---- rustic_checks::check_1 stdout ----
hello from the learner

thread 'rustic_checks::check_1' (12) panicked at main.rs:20:30:
sum(1, 2)
should give 3
but gave    0
note: run with \`RUST_BACKTRACE=1\` environment variable to display a backtrace

---- rustic_checks::check_2 stdout ----

thread 'rustic_checks::check_2' (13) panicked at main.rs:2:5:
not yet implemented


failures:
    rustic_checks::check_1
    rustic_checks::check_2

test result: FAILED. 1 passed; 2 failed
`

test('each check gets its own result and message', () => {
  assert.deepEqual(readChecks(STDOUT, ['a', 'b', 'c']), [
    { name: 'a', passed: true },
    { name: 'b', passed: false, message: 'sum(1, 2)\nshould give 3\nbut gave    0' },
    { name: 'c', passed: false, message: 'There is still a `todo!()` here.' },
  ])
})

test('checks that never ran are not passed, and 1 is not mistaken for 10', () => {
  assert.deepEqual(readChecks('', ['a']), [{ name: 'a', passed: false, message: undefined }])
  const names = Array.from({ length: 11 }, (_, i) => String(i))
  assert.equal(readChecks('test rustic_checks::check_10 ... ok\n', names)[1].passed, false)
})

test('printed text must match, but spaces at line ends do not matter', () => {
  const output = { success: true, compiled: true, stderr: '' }
  assert.equal(readPrinted({ ...output, stdout: 'a \nb\n' }, 'a\nb\n').passed, true)
  assert.match(readPrinted({ ...output, stdout: '' }, 'a\n').message!, /but printed:\n\(nothing\)/)
  assert.equal(readPrinted({ ...output, success: false, stdout: 'a\n' }, 'a\n').passed, false)
})
