import { Info } from 'lucide';
import { fill, h, icon } from './dom';
import { PENDING_NOTE, SCRIPTS, chooseScript, currentScript, isAvailable, onScriptChange } from './scripts';

/** Script selector plus the plain note about scripts still to come. */
export function scriptPicker(): { picker: HTMLElement; note: HTMLElement | null } {
  const group = h('div', { class: 'segmented', role: 'radiogroup', 'aria-label': 'Aksara' });
  const paint = () => {
    const current = currentScript();
    fill(group,
      ...SCRIPTS.map((s) => {
        const ok = isAvailable(s.id);
        return h(
          'button',
          {
            type: 'button',
            role: 'radio',
            'aria-checked': String(s.id === current.id),
            disabled: !ok,
            title: ok ? undefined : 'Menyusul',
            onclick: () => chooseScript(s.id),
          },
          s.name,
          ok ? null : h('span', { class: 'later' }, 'menyusul'),
        );
      }),
    );
  };
  paint();
  onScriptChange(paint);
  const picker = h('div', { class: 'toolbar-group' }, h('span', { class: 'eyebrow' }, 'Aksara'), group);
  const pending = SCRIPTS.some((s) => !isAvailable(s.id));
  const note = pending ? h('p', { class: 'toolbar-note' }, icon(Info, 16), PENDING_NOTE) : null;
  return { picker, note };
}
