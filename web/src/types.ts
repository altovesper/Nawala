/** Shapes returned by the WASM bindings. Ranges are UTF-16 offsets. */
export interface Span {
  start: number;
  end: number;
}

export interface Segment {
  latin: Span;
  aksara: Span;
}

export type EVowel = 'pepet' | 'taling';

export interface Choice {
  latin: Span;
  kind: 'e_vowel';
  chosen: EVowel;
  /** Who decided it: the engine's fallback, the caller, or the e lexicon. */
  source: 'default' | 'caller' | 'lexicon';
}

export interface Transliteration {
  text: string;
  segments: Segment[];
  choices: Choice[];
  confidence: 'pasti' | 'perlu_cek';
  guideline: string;
}

export interface Reading {
  text: string;
  segments: Segment[];
}

export interface TransliterateOptions {
  script: string;
  spacing: 'continuous' | 'keep';
  eChoices: { at: number; vowel: EVowel }[];
}

/** One checker finding. `safe` fixes never change what the text says. */
export interface Finding {
  code: string;
  range: Span;
  message: string;
  fix: { range: Span; replacement: string } | null;
  safe: boolean;
}
