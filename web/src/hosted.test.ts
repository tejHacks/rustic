import assert from 'node:assert/strict'
import { test } from 'node:test'
import { searchText, withoutCargoProgress } from './hosted.ts'

test('search follows the same rules as Seek', () => {
  const lines = (q: string) => searchText('f', 'Rust\nrust\nRUST', q).map((h) => h.line)
  assert.deepEqual(lines('rust'), [1, 2, 3])
  assert.deepEqual(lines('Rust'), [1])
  assert.deepEqual(searchText('f', 'Olá, World world!', 'world')[0].parts, [['Olá, ', false], ['World', true], [' ', false], ['world', true], ['!', false]])
  assert.deepEqual(searchText('f', 'none', 'zzz'), [])
})

test('cargo progress is hidden but messages stay', () => {
  const stderr = '   Compiling playground v0.0.1 (/playground)\nwarning: unused\n    Finished `dev` profile\n     Running `target/debug/playground`\npanicked!\n'
  assert.equal(withoutCargoProgress(stderr), 'warning: unused\npanicked!')
})
