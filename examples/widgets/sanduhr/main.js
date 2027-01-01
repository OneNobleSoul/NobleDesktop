// An hourglass. It shows all there is to a widget: state, options, a click and something to remember.
const svg = document.querySelector('svg');
const label = document.querySelector('span');
const top = document.querySelector('#top');
const bottom = document.querySelector('#bottom');

/** When it was last turned over. That is all it has to remember. */
let turnedAt = 0;
let timer;
/** From the last drawing. */
let ran = 0;

const total = () => noble.state.options.minutes * 60_000;
function elapsed() {
  const time = Math.max(0, Date.now() - turnedAt);
  return noble.state.options.repeat ? time % total() : Math.min(time, total());
}

const clock = (ms) => {
  const seconds = Math.ceil(ms / 1000);
  return `${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`;
};

function draw() {
  const { options, language, paused } = noble.state;
  const time = elapsed();
  const left = total() - time;
  const done = time / total();
  // The glass gets narrow towards the middle, so the sand does not sink evenly.
  const upper = 70 - 44 * Math.sqrt(1 - done);
  const lower = 124 - 44 * (1 - Math.sqrt(1 - done));
  top.setAttribute('d', left ? `M0 ${upper}Q50 ${upper + 7} 100 ${upper}V70H0z` : '');
  bottom.setAttribute('d', done ? `M0 ${lower + 9}Q50 ${lower - 9} 100 ${lower + 9}V140H0z` : '');
  label.textContent = left ? clock(left) : { de: 'Umdrehen', en: 'Turn over' }[language];
  document.body.className = `${options.sand} ${left ? 'runs' : ''}`;
  // It starts over by itself.
  if (time < ran) turn();
  ran = time;

  clearTimeout(timer);
  // `paused`: nobody can see the desktop right now, or it is saving power.
  if (left && !paused) timer = setTimeout(draw, left % 1000 || 1000);
}

function turn() {
  svg.animate([{ rotate: '-180deg' }, { rotate: '0deg' }], { duration: 700, easing: 'cubic-bezier(0.6, 0, 0.2, 1)' });
}

document.querySelector('button').addEventListener('click', () => {
  // What has run through is now on top again.
  turnedAt = Date.now() - (total() - elapsed());
  ran = 0;
  noble.save({ turnedAt });
  turn();
  draw();
});

// What was stored comes before the first state, and again when another place of this widget has saved something.
noble.on('store', (stored) => {
  const before = turnedAt;
  turnedAt = stored?.turnedAt ?? 0;
  if (!noble.state || turnedAt === before) return;
  ran = 0;
  turn();
  draw();
});
noble.on('state', () => {
  // With other options the numbers start anew.
  ran = 0;
  draw();
});
