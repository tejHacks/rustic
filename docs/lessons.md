# How a lesson is written

One Markdown file per lesson in `lessons/`, in the order of the numbers. `Project:` in front of the title marks a bigger build at the end of a group.

    # Title
    stage: Basics
    learn: What you can do afterwards (repeat this line)
    react: The same idea for someone who knows React (optional)

    Text. `code` and **bold** work.

    ## A heading

    - a list, one line for each item

    > A tip or a warning.

    ? A question to check yourself
    = The answer, on one line

After the header, these blocks are special:

| Block | What it is |
| --- | --- |
| ` ```rust ` | A whole program. Follow it with ` ```output `, exactly what it prints. |
| ` ```rust fails ` | A program that is broken on purpose. ` ```output ` holds part of the error. |
| ` ```text ` | A diagram, or code that isn't run. |

Each `# Exercise: Title` starts something to do. It has text, one or more `hint: ` lines, and:

| Block | What it is |
| --- | --- |
| ` ```start ` | The code people begin with. Use ` ```start broken ` if it doesn't compile on purpose. |
| ` ```solution ` | Code that passes, with no warnings. |
| ` ```check ` | One line for each check: `adds numbers: sum(1, 2) => 3` |
| ` ```prints ` | Instead of checks: what the program must print. |

`cargo test -p rustic` runs every sample, solution and starting point, and tells you what doesn't match.
