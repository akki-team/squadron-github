const fr = (navigator.language || '').toLowerCase().startsWith('fr')
const T = fr
  ? {
      search: 'Chercher un dépôt ou un projet Squadron…',
      withIssues: 'Projets avec les issues',
      withSub: (n) => `${n} · seuls ceux-ci affichent le bouton Issues`,
      without: 'Sans les issues',
      withoutSub: (n) => `${n} projet${n > 1 ? 's' : ''} · pas de bouton Issues`,
      addIssues: 'Ajouter les issues',
      addRepo: 'Ajouter un dépôt (propriétaire/nom)…',
      suggested: 'Dépôts de vos projets',
      open: (n) => `${n} ouverte${n > 1 ? 's' : ''}`,
      remote: 'remote',
      remove: (x) => `Retirer ${x}`,
      none: 'Aucun projet sur GitHub parmi vos projets Squadron.',
      noMatch: 'Aucun résultat.',
      hint: 'Un projet affiche les issues de son remote GitHub. Ajoutez un autre dépôt quand ses issues vivent ailleurs. Les projets qui ne sont pas sur GitHub ne sont pas listés.',
      shown: (n, all) => `Bouton Issues dans ${n} projet${n > 1 ? 's' : ''} sur ${all}`,
      loading: 'Chargement des projets…',
    }
  : {
      search: 'Find a repository or a Squadron project…',
      withIssues: 'Projects with issues',
      withSub: (n) => `${n} · only these show the Issues button`,
      without: 'Without issues',
      withoutSub: (n) => `${n} project${n > 1 ? 's' : ''} · no Issues button`,
      addIssues: 'Add issues',
      addRepo: 'Add a repository (owner/name)…',
      suggested: 'Repositories of your projects',
      open: (n) => `${n} open`,
      remote: 'remote',
      remove: (x) => `Remove ${x}`,
      none: 'None of your Squadron projects is on GitHub.',
      noMatch: 'No match.',
      hint: 'A project shows the issues of its GitHub remote. Add another repository when its issues live elsewhere. Projects that are not on GitHub are not listed.',
      shown: (n, all) => `Issues button in ${n} of ${all} projects`,
      loading: 'Loading projects…',
    }

const h = (tag, props = {}, ...children) => {
  const el = document.createElement(tag)
  for (const [k, v] of Object.entries(props)) {
    if (v === undefined || v === null || v === false) continue
    if (k.startsWith('on')) el.addEventListener(k.slice(2), v)
    else if (k === 'class') el.className = v
    else if (k === 'value') el.value = v
    else if (k === 'style') el.style.cssText = v
    else el.setAttribute(k, v === true ? '' : v)
  }
  for (const c of children.flat(Infinity)) if (c !== null && c !== undefined && c !== false) el.append(c instanceof Node ? c : String(c))
  return el
}
const svg = (d, size = 12) => {
  const el = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  el.setAttribute('width', size)
  el.setAttribute('height', size)
  el.setAttribute('viewBox', '0 0 12 12')
  el.innerHTML = d
  return el
}
const X = () => svg('<path d="M3 3l6 6M9 3l-6 6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>')
const PLUS = () => svg('<path d="M6 2v8M2 6h8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>')
const CHEV = (open) => svg(`<path d="M4.5 2.5L8 6l-3.5 3.5" stroke="currentColor" stroke-width="1.5" fill="none" stroke-linecap="round" transform="rotate(${open ? 90 : 0} 6 6)"/>`)
const SEARCH = () => svg('<circle cx="5.2" cy="5.2" r="3.6" stroke="currentColor" stroke-width="1.3" fill="none"/><path d="M8 8l2.8 2.8" stroke="currentColor" stroke-width="1.3" stroke-linecap="round"/>', 13)
const home = (path) => path.replace(/\/+$/, '').replace(/^\/(home|Users)\/[^/]+/, '~')
const has = (s, ...xs) => xs.join(' ').toLowerCase().includes(s.toLowerCase())
const hl = (text, s) => {
  const i = s ? text.toLowerCase().indexOf(s.toLowerCase()) : -1
  return i < 0 ? text : [text.slice(0, i), h('mark', {}, text.slice(i, i + s.length)), text.slice(i + s.length)]
}
const dot = (p) => h('span', { class: 'dot', style: /^#[0-9a-f]{6}$/i.test(p.color || '') ? `background:${p.color}` : null })
const same = (a, b) => a.toLowerCase() === b.toLowerCase()

const state = { loaded: false, projects: [], counts: {}, asked: new Set(), error: '' }
const ui = { s: '', fold: true, open: null, q: '', focus: null }

function setRepos(p, repos) {
  p.repos = repos
  squadron.send({ type: 'set', folder: p.folder, repos })
  render()
}

function askCount(repo) {
  const key = repo.toLowerCase()
  if (state.asked.has(key)) return
  state.asked.add(key)
  squadron.send({ type: 'count', repo })
}

function chip(p, repo, s) {
  askCount(repo)
  const n = state.counts[repo.toLowerCase()]
  return h(
    'span',
    { class: `chip${s && has(s, repo) ? ' hit' : ''}` },
    h('b', {}, repo),
    typeof n === 'number' && h('span', { class: 'muted' }, T.open(n)),
    p.remote && same(p.remote, repo) && h('small', {}, T.remote),
    h('button', { class: 'icon', title: T.remove(repo), 'aria-label': T.remove(repo), onclick: () => setRepos(p, p.repos.filter((r) => !same(r, repo))) }, X()),
  )
}

function combo(p) {
  const key = p.folder
  const open = ui.open === key
  const q = ui.q.trim()
  const known = [...new Set(state.projects.map((x) => x.remote).filter(Boolean))].filter((r) => !p.repos.some((x) => same(x, r)) && (!q || has(q, r)))
  const add = (repo) => {
    ui.focus = key
    if (!repo) return
    const remote = state.projects.find((x) => x.remote && same(x.remote, repo))?.remote
    if (remote) return setRepos(p, [...p.repos, remote])
    ui.q = ''
    squadron.send({ type: 'add', folder: p.folder, repo })
    render()
  }
  const input = h('input', {
    class: 'field',
    type: 'search',
    placeholder: T.addRepo,
    spellcheck: 'false',
    value: open ? ui.q : '',
    'data-focus': key,
    onfocus: () => {
      if (ui.open === key) return
      ui.open = key
      ui.q = ''
      ui.focus = key
      render()
    },
    oninput: (e) => ((ui.q = e.target.value), (ui.focus = key), render()),
    onkeydown: (e) => {
      if (e.key === 'Escape') e.target.blur()
      if (e.key === 'Enter') add(known.find((r) => same(r, q)) || (q.includes('/') ? q : known[0] || ''))
    },
    onblur: () =>
      setTimeout(() => {
        if (ui.open === key && document.activeElement?.dataset.focus !== key) {
          ui.open = null
          ui.q = ''
          render()
        }
      }, 0),
  })
  if (!open) return h('div', { class: 'combo' }, input)
  return h(
    'div',
    { class: 'combo' },
    input,
    h(
      'div',
      { class: 'drop', onmousedown: (e) => e.preventDefault() },
      known.length
        ? [h('div', { class: 'ghd' }, h('b', {}, T.suggested), h('code', {}, 'github.com')), known.slice(0, 50).map((r) => h('button', { class: 'opt', onmousedown: (e) => (e.preventDefault(), add(r)) }, h('span', { class: 'oname' }, r)))]
        : h('p', { class: 'meta pad' }, q.includes('/') ? `↵ ${q}` : T.noMatch),
    ),
  )
}

function projectRow(p, s) {
  return h(
    'div',
    { class: 'item' },
    h('div', { class: 'jrow' }, h('span', { class: 'what' }, h('strong', {}, dot(p), h('span', {}, hl(p.name, s))), h('small', { class: 'mono' }, home(p.folder)))),
    h('div', { class: 'picker' }, h('div', { class: 'chips' }, p.repos.map((r) => chip(p, r, s))), combo(p)),
  )
}

function looseRow(p, s) {
  return h(
    'div',
    { class: 'lrow' },
    dot(p),
    h('span', { class: 'nm' }, hl(p.name, s)),
    h('code', {}, p.remote),
    h('button', { onclick: () => setRepos(p, [p.remote]) }, PLUS(), T.addIssues),
  )
}

function render() {
  const app = document.getElementById('app')
  if (!state.loaded) return app.replaceChildren(h('p', { class: 'meta empty' }, T.loading))
  const s = ui.s.trim()
  const fits = (p) => !s || has(s, p.name, home(p.folder), p.remote || '', ...p.repos)
  const withIssues = state.projects.filter((p) => p.repos.length)
  const without = state.projects.filter((p) => !p.repos.length && p.remote)
  const rows = withIssues.filter(fits)
  const loose = without.filter(fits)
  const unfold = ui.fold || !!s
  app.replaceChildren(
    ...[
      h(
        'label',
        { class: 'search' },
        SEARCH(),
        h('input', { class: 'field', type: 'search', placeholder: T.search, spellcheck: 'false', value: ui.s, 'data-focus': 'search', oninput: (e) => ((ui.s = e.target.value), (ui.focus = 'search'), render()) }),
      ),
      !state.projects.length && h('p', { class: 'meta empty' }, T.none),
      state.projects.length > 0 && [
        h('h4', {}, T.withIssues, h('small', {}, T.withSub(withIssues.length))),
        rows.length > 0 && h('div', { class: 'box' }, rows.map((p) => projectRow(p, s))),
        without.length > 0 &&
          h(
            'div',
            { class: 'box fold-box' },
            h('div', { class: 'fold-head' }, h('button', { class: 'fold', 'aria-expanded': String(unfold), onclick: () => ((ui.fold = !ui.fold), render()) }, CHEV(unfold), T.without, h('span', { class: 'n' }, T.withoutSub(without.length)))),
            unfold && loose.map((p) => looseRow(p, s)),
          ),
        s && !rows.length && !loose.length && h('p', { class: 'meta empty' }, T.noMatch),
      ],
      state.error && h('p', { class: 'bad' }, state.error),
      h('p', { class: 'hint' }, T.hint),
      state.projects.length > 0 && h('div', { class: 'shown' }, h('b', {}, T.shown(withIssues.length, state.projects.length)), withIssues.map((p) => h('span', { class: 'mini' }, dot(p), p.name))),
    ]
      .flat(Infinity)
      .filter(Boolean),
  )
  const focus = ui.focus && document.querySelector(`[data-focus="${CSS.escape(ui.focus)}"]`)
  ui.focus = null
  if (focus) {
    focus.focus()
    focus.setSelectionRange?.(focus.value.length, focus.value.length)
  }
}

squadron.on((msg) => {
  if (msg?.type === 'count') {
    if (typeof msg.n === 'number') state.counts[msg.repo.toLowerCase()] = msg.n
    return render()
  }
  if (msg?.type === 'error') {
    state.error = msg.message
    return render()
  }
  if (msg?.type !== 'settings') return
  state.projects = msg.projects.map((p) => ({ ...p, repos: p.repos || [] }))
  state.error = ''
  state.loaded = true
  if (ui.open) ui.focus = ui.open
  render()
})

render()
squadron.send({ type: 'ready' })
