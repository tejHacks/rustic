import { rustLanguage } from '@codemirror/lang-rust'
import { highlightCode } from '@lezer/highlight'
import type { ReactNode } from 'react'
import { colors } from './Editor'

/** Coloured code that can't be edited. */
export function Code({ code }: { code: string }) {
  const parts: ReactNode[] = []
  highlightCode(
    code.trimEnd(),
    rustLanguage.parser.parse(code),
    colors,
    (text, classes) => parts.push(classes ? <span key={parts.length} className={classes}>{text}</span> : text),
    () => parts.push('\n'),
  )
  return <pre className="code"><code>{parts}</code></pre>
}
