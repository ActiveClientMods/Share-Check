/* eslint-disable */
/** @typedef {import('../runtime.js').LocalizedString} LocalizedString */
/** @typedef {{}} Checkcoveredtext2Inputs */
/** @typedef {{ checks: NonNullable<unknown> }} CheckedInputs */
/** @typedef {{}} CheckingInputs */
/** @typedef {{}} Coverdarkshape2Inputs */
/** @typedef {{}} Coverimage1Inputs */
/** @typedef {{}} Coverlightshape2Inputs */
/** @typedef {{}} Coverredactionmark2Inputs */
/** @typedef {{}} Coversamecolor2Inputs */
/** @typedef {{}} Drophere1Inputs */
/** @typedef {{}} Failuredamaged1Inputs */
/** @typedef {{}} Failureencrypted1Inputs */
/** @typedef {{}} Failurefolder1Inputs */
/** @typedef {{}} Failureinuse2Inputs */
/** @typedef {{}} Failureinternal1Inputs */
/** @typedef {{}} Failurenoaccess2Inputs */
/** @typedef {{}} Failurenotfound2Inputs */
/** @typedef {{}} Failurestopped1Inputs */
/** @typedef {{}} Failuretimedout2Inputs */
/** @typedef {{}} Failuretoolarge2Inputs */
/** @typedef {{}} Failureunreadable1Inputs */
/** @typedef {{}} Failureunsupported1Inputs */
/** @typedef {{}} FilesInputs */
/** @typedef {{ problem: NonNullable<unknown>, page: NonNullable<unknown>, left: NonNullable<unknown>, top: NonNullable<unknown> }} Findingonpage2Inputs */
/** @typedef {{}} FindingsInputs */
/** @typedef {{}} Gapfurtherfindings2Inputs */
/** @typedef {{}} Gaphiddenlayers2Inputs */
/** @typedef {{}} Gaptextinimages3Inputs */
/** @typedef {{}} Gapunreadablefonts2Inputs */
/** @typedef {{ gaps: NonNullable<unknown> }} Notchecked1Inputs */
/** @typedef {{}} Nothingfound1Inputs */
/** @typedef {{}} Openlog1Inputs */
/** @typedef {{}} Openlogfailed2Inputs */
/** @typedef {{}} SummaryInputs */


export const checkcoveredtext2 = /** @type {(inputs: Checkcoveredtext2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Covered text`)
};

export const checked = /** @type {(inputs: CheckedInputs) => LocalizedString} */ (i) => {
	return /** @type {LocalizedString} */ (`Checked: ${i?.checks}`)
};

export const checking = /** @type {(inputs: CheckingInputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Checking.`)
};

export const coverdarkshape2 = /** @type {(inputs: Coverdarkshape2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Text under a dark bar`)
};

export const coverimage1 = /** @type {(inputs: Coverimage1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Text under an image`)
};

export const coverlightshape2 = /** @type {(inputs: Coverlightshape2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Text under a light shape`)
};

export const coverredactionmark2 = /** @type {(inputs: Coverredactionmark2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Text that is marked for removal but still there`)
};

export const coversamecolor2 = /** @type {(inputs: Coversamecolor2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Text in the colour of its background`)
};

export const drophere1 = /** @type {(inputs: Drophere1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Drop files here.`)
};

export const failuredamaged1 = /** @type {(inputs: Failuredamaged1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`This file is damaged, so nothing in it was checked. Ask for a new copy.`)
};

export const failureencrypted1 = /** @type {(inputs: Failureencrypted1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`This file needs a password. Remove the password and add the file again.`)
};

export const failurefolder1 = /** @type {(inputs: Failurefolder1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`This is a folder. Open it and add the files in it.`)
};

export const failureinuse2 = /** @type {(inputs: Failureinuse2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Another program uses this file. Close it there and add the file again.`)
};

export const failureinternal1 = /** @type {(inputs: Failureinternal1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Share Check made a mistake with this file, so its check is not complete.`)
};

export const failurenoaccess2 = /** @type {(inputs: Failurenoaccess2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`You may not open this file. Ask its owner for access, or copy it to a folder of your own.`)
};

export const failurenotfound2 = /** @type {(inputs: Failurenotfound2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`This file is no longer there. Check where it is and add it again.`)
};

export const failurestopped1 = /** @type {(inputs: Failurestopped1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`The check stopped before its end, so this file is not checked. It may be damaged or need too much memory.`)
};

export const failuretimedout2 = /** @type {(inputs: Failuretimedout2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`The check took longer than a minute and was stopped, so this file is not checked.`)
};

export const failuretoolarge2 = /** @type {(inputs: Failuretoolarge2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`This file is larger than 500 MB, so it was not checked.`)
};

export const failureunreadable1 = /** @type {(inputs: Failureunreadable1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Windows could not read this file. Copy it to this computer and add the copy.`)
};

export const failureunsupported1 = /** @type {(inputs: Failureunsupported1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Share Check can't check files of this kind.`)
};

export const files = /** @type {(inputs: FilesInputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Files`)
};

export const findingonpage2 = /** @type {(inputs: Findingonpage2Inputs) => LocalizedString} */ (i) => {
	return /** @type {LocalizedString} */ (`${i?.problem}, page ${i?.page}, ${i?.left} mm from the left, ${i?.top} mm from the top`)
};

export const findings = /** @type {(inputs: FindingsInputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Findings`)
};

export const gapfurtherfindings2 = /** @type {(inputs: Gapfurtherfindings2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`More findings than the 1000 that are shown`)
};

export const gaphiddenlayers2 = /** @type {(inputs: Gaphiddenlayers2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Hidden layers`)
};

export const gaptextinimages3 = /** @type {(inputs: Gaptextinimages3Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Text in images`)
};

export const gapunreadablefonts2 = /** @type {(inputs: Gapunreadablefonts2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Text in a font that can't be read`)
};

export const notchecked1 = /** @type {(inputs: Notchecked1Inputs) => LocalizedString} */ (i) => {
	return /** @type {LocalizedString} */ (`Not checked: ${i?.gaps}`)
};

export const nothingfound1 = /** @type {(inputs: Nothingfound1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Nothing found in what was checked.`)
};

export const openlog1 = /** @type {(inputs: Openlog1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Open log`)
};

export const openlogfailed2 = /** @type {(inputs: Openlogfailed2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`The log could not be opened.`)
};

export const summary = /** @type {(inputs: SummaryInputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Shows what a file would reveal before you send it.`)
};