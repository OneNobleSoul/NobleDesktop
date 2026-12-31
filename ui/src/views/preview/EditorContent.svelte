<script lang="ts">
  // A few lines of the real data model. Kinds: k keyword, t type, c comment, s string, empty plain.
  const lines: [kind: '' | 'k' | 't' | 'c' | 's', text: string][][] = [
    [['c', '/// A complete look, saved as one JSON file.']],
    [['k', 'pub struct '], ['t', 'Look'], ['', ' {']],
    [['', '    '], ['k', 'pub '], ['', 'id: '], ['t', 'String'], ['', ',']],
    [['', '    '], ['k', 'pub '], ['', 'name: '], ['t', 'LocalText'], ['', ',']],
    [['', '    '], ['k', 'pub '], ['', 'appearance: '], ['t', 'Appearance'], ['', ',']],
    [['', '}']],
    [],
    [['k', 'impl '], ['t', 'Look'], ['', ' {']],
    [['', '    '], ['c', '/// Keeps the parts people want to hold on to.']],
    [['', '    '], ['k', 'pub fn '], ['', 'apply(&'], ['k', 'self'], ['', ', keep: &['], ['t', 'Part'], ['', ']) {']],
    [['', '        '], ['k', 'for '], ['', 'part '], ['k', 'in '], ['t', 'Part'], ['', '::all() {']],
    [['', '            '], ['k', 'if '], ['', '!keep.contains(&part) {']],
    [['', '                part.copy_from('], ['s', '"look"'], ['', ');']],
    [['', '            }']],
    [['', '        }']],
    [['', '    }']],
    [['', '}']],
  ];
</script>

<div class="editor" aria-hidden="true">
  <pre>{#each lines as line, i (i)}<span class="n">{i + 1}</span>{#each line as [kind, text], j (j)}<span class={kind}>{text}</span>{/each}{'\n'}{/each}</pre>
</div>

<style>
  .editor { height: 100%; padding: 14px 0; overflow: hidden; }
  pre { margin: 0; font: 500 13px/1.62 'JetBrains Mono Variable', 'Cascadia Code', monospace; }
  .n { display: inline-block; width: 46px; margin-right: 18px; color: var(--w-muted); opacity: 0.6; text-align: right; }
  .k { color: color-mix(in oklab, #a45ad6 70%, var(--w-text)); }
  .t { color: color-mix(in oklab, #1693a5 70%, var(--w-text)); }
  .s { color: color-mix(in oklab, #3f9b4f 70%, var(--w-text)); }
  .c { color: var(--w-muted); font-style: italic; }
</style>
