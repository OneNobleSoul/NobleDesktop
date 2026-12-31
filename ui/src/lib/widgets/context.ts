import { getContext, setContext } from 'svelte';

const PREVIEW = Symbol('widget preview');

/** Widgets inside show sample content, start no subscription and cannot be used. */
export const setPreview = (): void => void setContext(PREVIEW, true);
export const isPreview = (): boolean => getContext<boolean | undefined>(PREVIEW) === true;
