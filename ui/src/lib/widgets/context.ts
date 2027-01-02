import { getContext, setContext } from 'svelte';

const PREVIEW = Symbol('widget preview');

/** Widgets inside show sample content, start no subscription and cannot be used. */
export const setPreview = (): void => void setContext(PREVIEW, true);
export const isPreview = (): boolean => getContext<boolean | undefined>(PREVIEW) === true;

const QUIET = Symbol('quiet widgets');

/** Widgets inside only show. They open no other window, which would take the focus from a game. */
export const setQuiet = (): void => void setContext(QUIET, true);
export const isQuiet = (): boolean => getContext<boolean | undefined>(QUIET) === true;
