const fr = (navigator.language || '').toLowerCase().startsWith('fr')
const T = fr
  ? {
      open: 'Ouvertes',
      mine: 'Les miennes',
      closed: 'Fermées',
      search: 'Chercher une issue',
      assigned: 'Assignées à vous',
      assignedHint: 'À donner à un agent ou à suivre',
      others: 'Autres issues ouvertes',
      closedSec: 'Fermées récemment',
      give: 'Donner à un agent',
      goto: 'Aller à l’agent',
      onIt: (n) => `${n} s’en occupe`,
      opened: (who, when, n) => `ouverte par ${who} · ${when} · ${n} commentaire${n > 1 ? 's' : ''}`,
      openedShort: (who, when) => `ouverte par ${who} · ${when}`,
      loading: 'Chargement des issues…',
      none: 'Aucune issue ici.',
      noRepo: 'Ce projet n’a pas de remote GitHub.',
      back: 'Retour à la liste',
      onGitHub: 'Ouvrir sur GitHub',
      image: 'Image',
      stOpen: 'Ouverte',
      stClosed: 'Fermée',
      assignTo: (who) => `assignée à ${who}`,
      nobody: 'personne',
      assignMe: 'M’assigner',
      unassignMe: 'Me désassigner',
      close: 'Fermer l’issue',
      reopen: 'Rouvrir l’issue',
      comment: 'Commenter',
      commentClose: 'Commenter et fermer',
      linkPr: 'Lier une pull request',
      openPrs: 'Pull requests ouvertes',
      noPr: 'Aucune pull request ouverte.',
      linked: (n) => `Liée à #${n}`,
      placeholder: 'Écrire un commentaire…',
      noBody: 'Pas de description.',
      ago: { now: 'à l’instant', m: (n) => `il y a ${n} min`, h: (n) => `il y a ${n} h`, d: (n) => (n === 1 ? 'hier' : `il y a ${n} jours`) },
    }
  : {
      open: 'Open',
      mine: 'Mine',
      closed: 'Closed',
      search: 'Search issues',
      assigned: 'Assigned to you',
      assignedHint: 'To give to an agent or to follow',
      others: 'Other open issues',
      closedSec: 'Recently closed',
      give: 'Give to an agent',
      goto: 'Go to agent',
      onIt: (n) => `${n} is on it`,
      opened: (who, when, n) => `opened by ${who} · ${when} · ${n} comment${n === 1 ? '' : 's'}`,
      openedShort: (who, when) => `opened by ${who} · ${when}`,
      loading: 'Loading issues…',
      none: 'No issue here.',
      noRepo: 'This project has no GitHub remote.',
      back: 'Back to the list',
      onGitHub: 'Open on GitHub',
      image: 'Image',
      stOpen: 'Open',
      stClosed: 'Closed',
      assignTo: (who) => `assigned to ${who}`,
      nobody: 'nobody',
      assignMe: 'Assign to me',
      unassignMe: 'Unassign me',
      close: 'Close issue',
      reopen: 'Reopen issue',
      comment: 'Comment',
      commentClose: 'Comment and close',
      linkPr: 'Link a pull request',
      openPrs: 'Open pull requests',
      noPr: 'No open pull request.',
      linked: (n) => `Linked to #${n}`,
      placeholder: 'Write a comment…',
      noBody: 'No description.',
      ago: { now: 'just now', m: (n) => `${n} min ago`, h: (n) => `${n} h ago`, d: (n) => (n === 1 ? 'yesterday' : `${n} days ago`) },
    }

const h = (tag, props = {}, ...children) => {
  const el = document.createElement(tag)
  for (const [k, v] of Object.entries(props)) {
    if (v === undefined || v === null || v === false) continue
    if (k.startsWith('on')) el.addEventListener(k.slice(2), v)
    else if (k === 'class') el.className = v
    else if (k === 'value') el.value = v
    else el.setAttribute(k, v === true ? '' : v)
  }
  for (const c of children.flat(Infinity)) if (c !== null && c !== undefined && c !== false) el.append(c instanceof Node ? c : String(c))
  return el
}
const icon = (paths, size = 12) => {
  const el = document.createElementNS('http://www.w3.org/2000/svg', 'svg')
  el.setAttribute('class', 'icon')
  el.setAttribute('width', size)
  el.setAttribute('height', size)
  el.setAttribute('viewBox', '0 0 24 24')
  el.innerHTML = paths
  return el
}
const PULL = '<circle cx="6" cy="6" r="2"/><circle cx="6" cy="18" r="2"/><circle cx="18" cy="18" r="2"/><path d="M6 8v8M18 16V9a3 3 0 0 0-3-3h-4M13 3l-3 3 3 3"/>'
const PERSONA = '<path d="M12 2.5l8.2 4.75v9.5L12 21.5l-8.2-4.75v-9.5z"/><circle cx="12" cy="10.2" r="2.2"/><path d="M7.8 16.2c.9-1.8 2.4-2.7 4.2-2.7s3.3.9 4.2 2.7"/>'
const BACK = '<path d="M19 12H5M11 6l-6 6 6 6"/>'
const EXTERNAL = '<path d="M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5"/>'
const IMAGE = '<rect x="3" y="4" width="18" height="16" rx="2"/><circle cx="9" cy="10" r="1.6"/><path d="M21 16l-5-5-9 9"/>'

const rich = (c) => {
  if (!c.html) return c.body || ''
  const doc = new DOMParser().parseFromString(c.html, 'text/html')
  for (const img of doc.querySelectorAll('img')) img.replaceWith(picture({ src: img.getAttribute('src'), alt: img.getAttribute('alt') || '', width: img.getAttribute('width') || '' }))
  return [...doc.body.childNodes].map((n) => document.adoptNode(n))
}
const picture = ({ src, alt, width }) =>
  state.images[src]
    ? h('img', { src: state.images[src], alt, width: width || undefined })
    : h('span', { class: 'img', 'data-src': src, 'data-alt': alt, 'data-width': width }, icon(IMAGE, 13), alt || T.image)

const ago = (iso) => {
  const s = (Date.now() - Date.parse(iso)) / 1000
  if (!(s >= 0)) return ''
  if (s < 60) return T.ago.now
  if (s < 3600) return T.ago.m(Math.floor(s / 60))
  if (s < 86400) return T.ago.h(Math.floor(s / 3600))
  return T.ago.d(Math.floor(s / 86400))
}
const initials = (login) => (login || '').replace(/[^a-z0-9]/gi, '').slice(0, 2)

const state = { list: null, closedList: null, filter: 'open', q: '', loading: true, issue: null, images: {}, pulls: null, error: '', busy: false }

const send = (message) => squadron.send(message)

const app = document.getElementById('app')
const listView = h('div')
const issueView = h('div', { hidden: true })
const errorBox = h('p', { class: 'bad', hidden: true })
const segs = ['open', 'mine', 'closed'].map((f) => h('button', { 'aria-pressed': String(f === 'open'), onclick: () => setFilter(f) }, T[f], h('small')))
const search = h('input', { class: 'search', type: 'search', placeholder: T.search, 'aria-label': T.search, oninput: (e) => ((state.q = e.target.value), renderList()) })
const listBody = h('div')
listView.append(h('div', { class: 'bar' }, h('div', { class: 'seg', role: 'group' }, segs), search), listBody)
app.append(errorBox, listView, issueView)

function setFilter(f) {
  state.filter = f
  segs.forEach((b, i) => b.setAttribute('aria-pressed', String(['open', 'mine', 'closed'][i] === f)))
  if (f === 'closed' && !state.closedList) send({ type: 'refresh', closed: true })
  renderList()
}

function prTag(pr) {
  if (!pr) return null
  const tone = pr.state === 'merged' ? 'merged' : pr.state === 'open' ? pr.checks || '' : ''
  return h('span', { class: `pt ${tone}`, title: `#${pr.number} · ${pr.state}` }, icon(PULL, 11), pr.number)
}

function status(i) {
  if (i.agent?.pr && i.agent.pr.state !== 'closed') return prTag(i.agent.pr)
  if (i.agent) return h('span', { class: 'working' }, h('i'), T.onIt(i.agent.name))
  return null
}

function action(i, primary) {
  if (i.agent) return h('button', { class: 'act', onclick: (e) => (e.stopPropagation(), send({ type: 'goto', agent: i.agent.id })) }, icon(PERSONA), T.goto)
  if (i.state === 'closed') return h('span')
  return h('button', { class: `act${primary ? ' primary' : ''}`, onclick: (e) => (e.stopPropagation(), send({ type: 'give', repo: i.repo, number: i.number })) }, T.give)
}

function row(i, primary, many) {
  const who = i.assignees[0]
  return h(
    'div',
    { class: 'row', role: 'button', tabindex: '0', onclick: () => openIssue(i), onkeydown: (e) => e.key === 'Enter' && openIssue(i) },
    h('span', { class: `dot${i.state === 'closed' ? ' closed' : ''}` }),
    h(
      'div',
      { class: 'main' },
      h('div', { class: 'ttl' }, h('span', { class: 'num' }, `#${i.number}`), h('b', {}, i.title)),
      h('div', { class: 'meta' }, i.labels.slice(0, 2).map((l) => h('span', { class: 'lbl' }, l)), many && h('span', {}, i.repo), status(i) || h('span', {}, T.opened(i.author, ago(i.created), i.comments))),
    ),
    h('span', { class: `av${who ? '' : ' none'}`, title: i.assignees.join(', ') || T.nobody }, initials(who)),
    action(i, primary),
  )
}

function matches(i) {
  const q = state.q.trim().toLowerCase()
  return !q || `#${i.number} ${i.title} ${i.labels.join(' ')} ${i.author}`.toLowerCase().includes(q)
}

function renderList() {
  const list = state.list
  const counts = list ? [list.issues.length, list.issues.filter((i) => i.assignees.includes(list.me)).length, state.closedList ? state.closedList.issues.length : ''] : ['', '', '']
  segs.forEach((b, i) => (b.querySelector('small').textContent = counts[i]))
  if (state.loading && !list) return listBody.replaceChildren(h('p', { class: 'empty' }, T.loading))
  if (list && !list.repos.length) return listBody.replaceChildren(h('p', { class: 'empty' }, T.noRepo))
  const source = state.filter === 'closed' ? state.closedList : list
  if (!source) return listBody.replaceChildren(h('p', { class: 'empty' }, T.loading))
  const many = source.repos.length > 1
  const shown = source.issues.filter(matches)
  const section = (title, hint, items, primary) =>
    items.length > 0 && [h('div', { class: 'sec' }, title, hint && h('small', {}, hint)), h('div', { class: 'list' }, items.map((i) => row(i, primary, many)))]
  if (state.filter === 'closed') return listBody.replaceChildren(...[section(T.closedSec, '', shown, false) || h('p', { class: 'empty' }, T.none)].flat())
  const mine = shown.filter((i) => i.assignees.includes(list.me))
  const parts = [section(T.assigned, T.assignedHint, mine, true), state.filter === 'open' && section(T.others, '', shown.filter((i) => !mine.includes(i)), false)].flat().filter(Boolean)
  listBody.replaceChildren(...(parts.length ? parts : [h('p', { class: 'empty' }, T.none)]))
}

function openIssue(i) {
  state.issue = { ...i, thread: null }
  state.images = {}
  state.pulls = null
  send({ type: 'open', repo: i.repo, number: i.number })
  renderIssue()
}

function backToList() {
  state.issue = null
  issueView.hidden = true
  listView.hidden = false
  send({ type: 'refresh' })
}

let draftText = ''
let menuOpen = false

function renderIssue() {
  const i = state.issue
  if (!i) return
  listView.hidden = true
  issueView.hidden = false
  const closed = i.state === 'closed'
  const mine = i.me && i.assignees.includes(i.me)
  const act = (message) => () => ((state.busy = true), send({ ...message, repo: i.repo, number: i.number }), renderIssue())
  const text = h('textarea', { 'aria-label': T.comment, placeholder: T.placeholder, value: draftText, oninput: (e) => ((draftText = e.target.value), sync()) })
  const commentBtn = h('button', { class: 'primary', onclick: () => post(false) }, T.comment)
  const closeBtn = h('button', { class: 'ghost', onclick: () => post(true) }, closed ? T.comment : T.commentClose)
  const sync = () => (commentBtn.disabled = closeBtn.disabled = state.busy || !draftText.trim())
  const post = (close) => {
    if (!draftText.trim()) return
    state.busy = true
    send({ type: 'comment', repo: i.repo, number: i.number, body: draftText, close: close && !closed })
    draftText = ''
    renderIssue()
  }
  const menu =
    menuOpen &&
    h(
      'div',
      { class: 'menu' },
      h('div', { class: 'h' }, T.openPrs),
      state.pulls === null
        ? h('p', { class: 'note', style: 'padding:0 8px' }, T.loading)
        : state.pulls.length
          ? state.pulls.map((p) =>
              h('button', { onclick: () => ((draftText = (draftText.trim() ? draftText.trim() + '\n' : '') + T.linked(p.number)), (menuOpen = false), renderIssue()) }, h('span', { class: 'num' }, `#${p.number}`), h('span', {}, p.title)),
            )
          : h('p', { class: 'note', style: 'padding:0 8px' }, T.noPr),
    )
  issueView.replaceChildren(
    h(
      'div',
      { class: 'head' },
      h('button', { class: 'sq', 'aria-label': T.back, title: T.back, onclick: backToList }, icon(BACK, 14)),
      h('span', { class: 'where' }, h('b', {}, `#${i.number}`), ` · ${i.repo}`),
      i.url && h('a', { class: 'ghost', href: i.url }, icon(EXTERNAL, 13), T.onGitHub),
    ),
    h('h2', {}, i.title),
    h(
      'div',
      { class: 'meta' },
      h('span', { class: `pill ${closed ? 'closed' : 'open'}` }, closed ? T.stClosed : T.stOpen),
      i.labels.map((l) => h('span', { class: 'lbl' }, l)),
      h('span', {}, T.openedShort(i.author, ago(i.created))),
      h('span', {}, T.assignTo(i.assignees.join(', ') || T.nobody)),
      status(i),
    ),
    h(
      'div',
      { class: 'actions' },
      i.agent
        ? h('button', { onclick: () => send({ type: 'goto', agent: i.agent.id }) }, icon(PERSONA), T.goto)
        : !closed && h('button', { class: 'primary', onclick: () => send({ type: 'give', repo: i.repo, number: i.number }) }, T.give),
      i.me && h('button', { class: 'ghost', disabled: state.busy, onclick: act({ type: 'assign', on: !mine }) }, mine ? T.unassignMe : T.assignMe),
      h('button', { class: 'ghost', disabled: state.busy, onclick: act({ type: 'state', closed: !closed }) }, closed ? T.reopen : T.close),
    ),
    h('div', { class: `prose body${i.html ? ' md' : ''}` }, i.thread === null ? '' : i.body ? rich(i) : h('span', { class: 'note' }, T.noBody)),
    h(
      'div',
      { class: 'thread' },
      i.thread === null
        ? h('p', { class: 'note' }, T.loading)
        : i.thread.map((c) => h('div', { class: 'cmt' }, h('span', { class: 'av' }, initials(c.author)), h('div', {}, h('div', { class: 'who' }, h('b', {}, c.author), ` · ${ago(c.created)}`), h('div', { class: `prose${c.html ? ' md' : ''}` }, rich(c))))),
    ),
    h(
      'div',
      { class: 'compose' },
      text,
      h(
        'div',
        { class: 'cfoot' },
        h(
          'div',
          { class: 'menuwrap' },
          h('button', { class: 'ghost', 'aria-expanded': String(menuOpen), onclick: () => ((menuOpen = !menuOpen), menuOpen && state.pulls === null && send({ type: 'pulls', repo: i.repo }), renderIssue()) }, icon(PULL, 13), T.linkPr),
          menu,
        ),
        h('span', { class: 'grow' }),
        closeBtn,
        commentBtn,
      ),
    ),
  )
  sync()
}

function showError(message) {
  errorBox.textContent = message || ''
  errorBox.hidden = !message
}

squadron.on((msg) => {
  if (!msg || typeof msg !== 'object') return
  if (msg.type === 'loading') return ((state.loading = true), renderList())
  if (msg.type === 'error') {
    state.busy = false
    state.loading = false
    showError(msg.message)
    if (state.issue) renderIssue()
    else renderList()
    return
  }
  showError('')
  if (msg.type === 'list') {
    state.loading = false
    if (msg.closed) state.closedList = msg
    else state.list = msg
    return renderList()
  }
  if (msg.type === 'issue' && state.issue && msg.issue.number === state.issue.number) {
    state.busy = false
    state.issue = msg.issue
    return renderIssue()
  }
  if (msg.type === 'images' && state.issue && msg.number === state.issue.number) {
    Object.assign(state.images, msg.images)
    for (const el of issueView.querySelectorAll('[data-src]')) if (state.images[el.dataset.src]) el.replaceWith(picture(el.dataset))
    return
  }
  if (msg.type === 'pulls') {
    state.pulls = msg.pulls
    return renderIssue()
  }
})

renderList()
send({ type: 'ready' })
