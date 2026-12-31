import type { Exercise, Output } from './api'

export type Check = { name: string; passed: boolean; message?: string }

/** The learner's code with the checks under it. The server's own tests do the same. */
export const withChecks = (code: string, exercise: Exercise) => `#![allow(unused)] ${code}\n${exercise.tests}`

/** Reads what the Rust test runner printed. A check it never reached counts as not passed. */
export function readChecks(stdout: string, names: string[]): Check[] {
  return names.map((name, i) => {
    const passed = new RegExp(`^test rustic_checks::check_${i} .*\\bok$`, 'm').test(stdout)
    if (passed) return { name, passed }
    const section = stdout.split(`---- rustic_checks::check_${i} stdout ----`)[1]?.split(/^---- |^failures:$/m)[0]
    const message = section
      ?.split(/panicked at .*:\n/)
      .at(-1)
      ?.replace(/^note: .*$/gm, '')
      .trim()
    return { name, passed, message: message?.replace(/^not yet implemented$/, 'There is still a `todo!()` here.') || undefined }
  })
}

const tidy = (text: string) => text.trimEnd().split('\n').map((l) => l.trimEnd()).join('\n')

/** For exercises that print: did it print exactly that? */
export function readPrinted(output: Output, prints: string): Check {
  const passed = output.success && tidy(output.stdout) === tidy(prints)
  return { name: 'prints exactly what was asked', passed, message: passed || !output.compiled ? undefined : `should print:\n${prints}\nbut printed:\n${output.stdout || '(nothing)'}`.trimEnd() }
}
