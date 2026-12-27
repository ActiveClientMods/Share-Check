/* eslint-disable */
import { getLocale, experimentalStaticLocale } from "../runtime.js"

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
import * as __en from "./en.js"
import * as __de from "./de.js"
/**
* | output |
* | --- |
* | "Covered text" |
*
* @param {Checkcoveredtext2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkcoveredtext2 = /** @type {((inputs?: Checkcoveredtext2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkcoveredtext2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkcoveredtext2(inputs)
	return __en.checkcoveredtext2(inputs)
});
export { checkcoveredtext2 as "checkCoveredText" }
/**
* | output |
* | --- |
* | "Checked: {checks}" |
*
* @param {CheckedInputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
export const checked = /** @type {((inputs: CheckedInputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<CheckedInputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checked(inputs)
	return __en.checked(inputs)
});
/**
* | output |
* | --- |
* | "Checking." |
*
* @param {CheckingInputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
export const checking = /** @type {((inputs?: CheckingInputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<CheckingInputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checking(inputs)
	return __en.checking(inputs)
});
/**
* | output |
* | --- |
* | "Text under a dark bar" |
*
* @param {Coverdarkshape2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const coverdarkshape2 = /** @type {((inputs?: Coverdarkshape2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Coverdarkshape2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.coverdarkshape2(inputs)
	return __en.coverdarkshape2(inputs)
});
export { coverdarkshape2 as "coverDarkShape" }
/**
* | output |
* | --- |
* | "Text under an image" |
*
* @param {Coverimage1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const coverimage1 = /** @type {((inputs?: Coverimage1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Coverimage1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.coverimage1(inputs)
	return __en.coverimage1(inputs)
});
export { coverimage1 as "coverImage" }
/**
* | output |
* | --- |
* | "Text under a light shape" |
*
* @param {Coverlightshape2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const coverlightshape2 = /** @type {((inputs?: Coverlightshape2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Coverlightshape2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.coverlightshape2(inputs)
	return __en.coverlightshape2(inputs)
});
export { coverlightshape2 as "coverLightShape" }
/**
* | output |
* | --- |
* | "Text that is marked for removal but still there" |
*
* @param {Coverredactionmark2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const coverredactionmark2 = /** @type {((inputs?: Coverredactionmark2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Coverredactionmark2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.coverredactionmark2(inputs)
	return __en.coverredactionmark2(inputs)
});
export { coverredactionmark2 as "coverRedactionMark" }
/**
* | output |
* | --- |
* | "Text in the colour of its background" |
*
* @param {Coversamecolor2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const coversamecolor2 = /** @type {((inputs?: Coversamecolor2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Coversamecolor2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.coversamecolor2(inputs)
	return __en.coversamecolor2(inputs)
});
export { coversamecolor2 as "coverSameColor" }
/**
* | output |
* | --- |
* | "Drop files here." |
*
* @param {Drophere1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const drophere1 = /** @type {((inputs?: Drophere1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Drophere1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.drophere1(inputs)
	return __en.drophere1(inputs)
});
export { drophere1 as "dropHere" }
/**
* | output |
* | --- |
* | "This file is damaged, so nothing in it was checked. Ask for a new copy." |
*
* @param {Failuredamaged1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const failuredamaged1 = /** @type {((inputs?: Failuredamaged1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Failuredamaged1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.failuredamaged1(inputs)
	return __en.failuredamaged1(inputs)
});
export { failuredamaged1 as "failureDamaged" }
/**
* | output |
* | --- |
* | "This file needs a password. Remove the password and add the file again." |
*
* @param {Failureencrypted1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const failureencrypted1 = /** @type {((inputs?: Failureencrypted1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Failureencrypted1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.failureencrypted1(inputs)
	return __en.failureencrypted1(inputs)
});
export { failureencrypted1 as "failureEncrypted" }
/**
* | output |
* | --- |
* | "This is a folder. Open it and add the files in it." |
*
* @param {Failurefolder1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const failurefolder1 = /** @type {((inputs?: Failurefolder1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Failurefolder1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.failurefolder1(inputs)
	return __en.failurefolder1(inputs)
});
export { failurefolder1 as "failureFolder" }
/**
* | output |
* | --- |
* | "Another program uses this file. Close it there and add the file again." |
*
* @param {Failureinuse2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const failureinuse2 = /** @type {((inputs?: Failureinuse2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Failureinuse2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.failureinuse2(inputs)
	return __en.failureinuse2(inputs)
});
export { failureinuse2 as "failureInUse" }
/**
* | output |
* | --- |
* | "Share Check made a mistake with this file, so its check is not complete." |
*
* @param {Failureinternal1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const failureinternal1 = /** @type {((inputs?: Failureinternal1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Failureinternal1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.failureinternal1(inputs)
	return __en.failureinternal1(inputs)
});
export { failureinternal1 as "failureInternal" }
/**
* | output |
* | --- |
* | "You may not open this file. Ask its owner for access, or copy it to a folder of your own." |
*
* @param {Failurenoaccess2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const failurenoaccess2 = /** @type {((inputs?: Failurenoaccess2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Failurenoaccess2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.failurenoaccess2(inputs)
	return __en.failurenoaccess2(inputs)
});
export { failurenoaccess2 as "failureNoAccess" }
/**
* | output |
* | --- |
* | "This file is no longer there. Check where it is and add it again." |
*
* @param {Failurenotfound2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const failurenotfound2 = /** @type {((inputs?: Failurenotfound2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Failurenotfound2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.failurenotfound2(inputs)
	return __en.failurenotfound2(inputs)
});
export { failurenotfound2 as "failureNotFound" }
/**
* | output |
* | --- |
* | "The check stopped before its end, so this file is not checked. It may be damaged or need too much memory." |
*
* @param {Failurestopped1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const failurestopped1 = /** @type {((inputs?: Failurestopped1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Failurestopped1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.failurestopped1(inputs)
	return __en.failurestopped1(inputs)
});
export { failurestopped1 as "failureStopped" }
/**
* | output |
* | --- |
* | "The check took longer than a minute and was stopped, so this file is not checked." |
*
* @param {Failuretimedout2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const failuretimedout2 = /** @type {((inputs?: Failuretimedout2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Failuretimedout2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.failuretimedout2(inputs)
	return __en.failuretimedout2(inputs)
});
export { failuretimedout2 as "failureTimedOut" }
/**
* | output |
* | --- |
* | "This file is larger than 500 MB, so it was not checked." |
*
* @param {Failuretoolarge2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const failuretoolarge2 = /** @type {((inputs?: Failuretoolarge2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Failuretoolarge2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.failuretoolarge2(inputs)
	return __en.failuretoolarge2(inputs)
});
export { failuretoolarge2 as "failureTooLarge" }
/**
* | output |
* | --- |
* | "Windows could not read this file. Copy it to this computer and add the copy." |
*
* @param {Failureunreadable1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const failureunreadable1 = /** @type {((inputs?: Failureunreadable1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Failureunreadable1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.failureunreadable1(inputs)
	return __en.failureunreadable1(inputs)
});
export { failureunreadable1 as "failureUnreadable" }
/**
* | output |
* | --- |
* | "Share Check can't check files of this kind." |
*
* @param {Failureunsupported1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const failureunsupported1 = /** @type {((inputs?: Failureunsupported1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Failureunsupported1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.failureunsupported1(inputs)
	return __en.failureunsupported1(inputs)
});
export { failureunsupported1 as "failureUnsupported" }
/**
* | output |
* | --- |
* | "Files" |
*
* @param {FilesInputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
export const files = /** @type {((inputs?: FilesInputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<FilesInputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.files(inputs)
	return __en.files(inputs)
});
/**
* | output |
* | --- |
* | "{problem}, page {page}, {left} mm from the left, {top} mm from the top" |
*
* @param {Findingonpage2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const findingonpage2 = /** @type {((inputs: Findingonpage2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Findingonpage2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.findingonpage2(inputs)
	return __en.findingonpage2(inputs)
});
export { findingonpage2 as "findingOnPage" }
/**
* | output |
* | --- |
* | "Findings" |
*
* @param {FindingsInputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
export const findings = /** @type {((inputs?: FindingsInputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<FindingsInputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.findings(inputs)
	return __en.findings(inputs)
});
/**
* | output |
* | --- |
* | "More findings than the 1000 that are shown" |
*
* @param {Gapfurtherfindings2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const gapfurtherfindings2 = /** @type {((inputs?: Gapfurtherfindings2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Gapfurtherfindings2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.gapfurtherfindings2(inputs)
	return __en.gapfurtherfindings2(inputs)
});
export { gapfurtherfindings2 as "gapFurtherFindings" }
/**
* | output |
* | --- |
* | "Hidden layers" |
*
* @param {Gaphiddenlayers2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const gaphiddenlayers2 = /** @type {((inputs?: Gaphiddenlayers2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Gaphiddenlayers2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.gaphiddenlayers2(inputs)
	return __en.gaphiddenlayers2(inputs)
});
export { gaphiddenlayers2 as "gapHiddenLayers" }
/**
* | output |
* | --- |
* | "Text in images" |
*
* @param {Gaptextinimages3Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const gaptextinimages3 = /** @type {((inputs?: Gaptextinimages3Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Gaptextinimages3Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.gaptextinimages3(inputs)
	return __en.gaptextinimages3(inputs)
});
export { gaptextinimages3 as "gapTextInImages" }
/**
* | output |
* | --- |
* | "Text in a font that can't be read" |
*
* @param {Gapunreadablefonts2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const gapunreadablefonts2 = /** @type {((inputs?: Gapunreadablefonts2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Gapunreadablefonts2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.gapunreadablefonts2(inputs)
	return __en.gapunreadablefonts2(inputs)
});
export { gapunreadablefonts2 as "gapUnreadableFonts" }
/**
* | output |
* | --- |
* | "Not checked: {gaps}" |
*
* @param {Notchecked1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const notchecked1 = /** @type {((inputs: Notchecked1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Notchecked1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.notchecked1(inputs)
	return __en.notchecked1(inputs)
});
export { notchecked1 as "notChecked" }
/**
* | output |
* | --- |
* | "Nothing found in what was checked." |
*
* @param {Nothingfound1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const nothingfound1 = /** @type {((inputs?: Nothingfound1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Nothingfound1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.nothingfound1(inputs)
	return __en.nothingfound1(inputs)
});
export { nothingfound1 as "nothingFound" }
/**
* | output |
* | --- |
* | "Open log" |
*
* @param {Openlog1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const openlog1 = /** @type {((inputs?: Openlog1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Openlog1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.openlog1(inputs)
	return __en.openlog1(inputs)
});
export { openlog1 as "openLog" }
/**
* | output |
* | --- |
* | "The log could not be opened." |
*
* @param {Openlogfailed2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const openlogfailed2 = /** @type {((inputs?: Openlogfailed2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Openlogfailed2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.openlogfailed2(inputs)
	return __en.openlogfailed2(inputs)
});
export { openlogfailed2 as "openLogFailed" }
/**
* | output |
* | --- |
* | "Shows what a file would reveal before you send it." |
*
* @param {SummaryInputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
export const summary = /** @type {((inputs?: SummaryInputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<SummaryInputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.summary(inputs)
	return __en.summary(inputs)
});