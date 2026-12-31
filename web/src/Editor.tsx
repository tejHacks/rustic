import { indentWithTab } from '@codemirror/commands'
import { rust } from '@codemirror/lang-rust'
import { HighlightStyle, indentUnit, syntaxHighlighting } from '@codemirror/language'
import { EditorState, Prec } from '@codemirror/state'
import { EditorView, keymap } from '@codemirror/view'
import { tags as t } from '@lezer/highlight'
import { basicSetup } from 'codemirror'
import { useEffect, useEffectEvent, useRef } from 'react'

export const colors = HighlightStyle.define([
  { tag: [t.keyword, t.modifier, t.operatorKeyword, t.controlKeyword], color: 'var(--code-keyword)' },
  { tag: [t.string, t.character, t.special(t.string)], color: 'var(--code-string)' },
  { tag: [t.number, t.bool], color: 'var(--code-number)' },
  { tag: [t.typeName, t.className, t.namespace], color: 'var(--code-type)' },
  { tag: [t.macroName, t.function(t.variableName), t.function(t.propertyName)], color: 'var(--code-call)' },
  { tag: [t.comment, t.meta], color: 'var(--code-comment)' },
])

type Props = { initial: string; onChange: (code: string) => void; onRun: () => void }

/** CodeMirror keeps its own text, so give this a new `key` to replace the code. */
export function Editor({ initial, onChange, onRun }: Props) {
  const box = useRef<HTMLDivElement>(null)
  const start = useRef(initial)
  const changed = useEffectEvent(onChange)
  const run = useEffectEvent(onRun)

  useEffect(() => {
    const view = new EditorView({
      parent: box.current!,
      state: EditorState.create({
        doc: start.current,
        extensions: [
          Prec.highest(keymap.of([{ key: 'Mod-Enter', run: () => (run(), true) }])),
          basicSetup,
          keymap.of([indentWithTab]),
          indentUnit.of('    '),
          rust(),
          syntaxHighlighting(colors),
          EditorView.contentAttributes.of({ 'aria-label': 'Rust code' }),
          EditorView.updateListener.of((u) => u.docChanged && changed(u.state.doc.toString())),
        ],
      }),
    })
    return () => view.destroy()
  }, [])

  return <div className="editor" ref={box} />
}
