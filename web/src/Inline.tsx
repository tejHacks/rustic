/** Shows `code` between backticks as code. */
export const Inline = ({ text }: { text: string }) =>
  text.split('`').map((part, i) => (i % 2 ? <code key={i}>{part}</code> : part))
