import type { Block } from './api'
import { Code } from './Code'
import { Inline } from './Inline'

type Props = { blocks: Block[]; onOpen: (code: string, from: HTMLElement) => void }

/** The text of a lesson or an exercise. `onOpen` puts a sample in the editor and runs it. */
export const Blocks = ({ blocks, onOpen }: Props) => blocks.map((block, i) => <One key={i} block={block} onOpen={onOpen} />)

function One({ block, onOpen }: { block: Block; onOpen: Props['onOpen'] }) {
  switch (block.kind) {
    case 'text':
      return <p><Inline text={block.text} /></p>
    case 'heading':
      return <h2><Inline text={block.text} /></h2>
    case 'list':
      return <ul>{block.items.map((item) => <li key={item}><Inline text={item} /></li>)}</ul>
    case 'note':
      return <aside className="note"><p><Inline text={block.text} /></p></aside>
    case 'diagram':
      return <pre className="diagram">{block.text.trimEnd()}</pre>
    case 'question':
      return (
        <details className="question">
          <summary><strong>Check yourself.</strong> <Inline text={block.text} /></summary>
          <p><Inline text={block.answer} /></p>
        </details>
      )
    case 'code':
      return (
        <figure className={block.fails ? 'sample fails' : 'sample'}>
          <figcaption>
            <span>{block.fails ? 'Broken on purpose' : 'Example'}</span>
            <button onClick={(e) => onOpen(block.code, e.currentTarget)}>Run it</button>
          </figcaption>
          <Code code={block.code} />
          <div className="printed">
            <span>{block.fails ? 'The error' : 'Prints'}</span>
            <pre>{block.output.trimEnd()}</pre>
          </div>
        </figure>
      )
  }
}
