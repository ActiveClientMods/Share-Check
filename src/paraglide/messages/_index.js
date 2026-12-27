/* eslint-disable */
import { getLocale, experimentalStaticLocale } from "../runtime.js"

/** @typedef {import('../runtime.js').LocalizedString} LocalizedString */
/** @typedef {{}} Addfiles1Inputs */
/** @typedef {{}} Adviceattachedfiles2Inputs */
/** @typedef {{}} Advicecomments1Inputs */
/** @typedef {{}} Advicecoveredtext2Inputs */
/** @typedef {{}} Advicedeletedtext2Inputs */
/** @typedef {{}} Advicehiddentext2Inputs */
/** @typedef {{}} Adviceofficeproperties2Inputs */
/** @typedef {{}} Adviceproperties1Inputs */
/** @typedef {{}} Adviceredactionmark2Inputs */
/** @typedef {{}} Advicetrackedtext2Inputs */
/** @typedef {{}} Backtofindings2Inputs */
/** @typedef {{}} Checkagain1Inputs */
/** @typedef {{}} Checkallagain2Inputs */
/** @typedef {{}} Checkattachedfiles2Inputs */
/** @typedef {{}} Checkcomments1Inputs */
/** @typedef {{}} Checkcoveredtext2Inputs */
/** @typedef {{}} Checkhiddentext2Inputs */
/** @typedef {{}} Checkproperties1Inputs */
/** @typedef {{}} Checktrackedchanges2Inputs */
/** @typedef {{ checks: NonNullable<unknown> }} CheckedInputs */
/** @typedef {{}} Choosefiles1Inputs */
/** @typedef {{ author: NonNullable<unknown> }} Commentby1Inputs */
/** @typedef {{}} CopyInputs */
/** @typedef {{ count: NonNullable<unknown> }} Countfiles1Inputs */
/** @typedef {{ count: NonNullable<unknown> }} Countfindings1Inputs */
/** @typedef {{}} Coverdarkshape2Inputs */
/** @typedef {{}} Coverimage1Inputs */
/** @typedef {{}} Coverlightshape2Inputs */
/** @typedef {{}} Coverredactionmark2Inputs */
/** @typedef {{}} Coversamecolor2Inputs */
/** @typedef {{}} Drawingpage1Inputs */
/** @typedef {{}} Droptocheck2Inputs */
/** @typedef {{}} EnlargeInputs */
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
/** @typedef {{}} Failureunpackstoolarge3Inputs */
/** @typedef {{}} Failureunreadable1Inputs */
/** @typedef {{}} Failureunsupported1Inputs */
/** @typedef {{}} FilesInputs */
/** @typedef {{}} Fittowidth2Inputs */
/** @typedef {{}} Gapembeddedfiles2Inputs */
/** @typedef {{}} Gapfurtherfindings2Inputs */
/** @typedef {{}} Gaphiddenlayers2Inputs */
/** @typedef {{}} Gaptextinimages3Inputs */
/** @typedef {{}} Gapunreadablefonts2Inputs */
/** @typedef {{}} Gapunreadableproperties2Inputs */
/** @typedef {{}} Keydelete1Inputs */
/** @typedef {{}} Kindpdf1Inputs */
/** @typedef {{}} Kindword1Inputs */
/** @typedef {{}} Nextpage1Inputs */
/** @typedef {{ gaps: NonNullable<unknown> }} Notchecked1Inputs */
/** @typedef {{}} Nothingfound1Inputs */
/** @typedef {{}} Openlog1Inputs */
/** @typedef {{}} Openlogfailed2Inputs */
/** @typedef {{}} Ordrop1Inputs */
/** @typedef {{}} Pagefailed1Inputs */
/** @typedef {{ page: NonNullable<unknown>, pageCount: NonNullable<unknown> }} Pageof1Inputs */
/** @typedef {{}} PagesInputs */
/** @typedef {{ page: NonNullable<unknown> }} Pictureofpage2Inputs */
/** @typedef {{ heading: NonNullable<unknown> }} Placebelow1Inputs */
/** @typedef {{}} Placedocument1Inputs */
/** @typedef {{ number: NonNullable<unknown> }} Placeendnotes1Inputs */
/** @typedef {{ number: NonNullable<unknown> }} Placefooter1Inputs */
/** @typedef {{ number: NonNullable<unknown> }} Placefootnotes1Inputs */
/** @typedef {{ number: NonNullable<unknown> }} Placeheader1Inputs */
/** @typedef {{ left: NonNullable<unknown>, top: NonNullable<unknown> }} Placeonpage2Inputs */
/** @typedef {{ page: NonNullable<unknown> }} Placepage1Inputs */
/** @typedef {{ number: NonNullable<unknown> }} Placeparagraph1Inputs */
/** @typedef {{}} Previouspage1Inputs */
/** @typedef {{ files: NonNullable<unknown>, found: NonNullable<unknown> }} Progressdone1Inputs */
/** @typedef {{ count: NonNullable<unknown> }} Progressrunning1Inputs */
/** @typedef {{}} Propertyauthor1Inputs */
/** @typedef {{}} Propertycategory1Inputs */
/** @typedef {{}} Propertychanged1Inputs */
/** @typedef {{}} Propertycompany1Inputs */
/** @typedef {{}} Propertycreated1Inputs */
/** @typedef {{}} Propertydescription1Inputs */
/** @typedef {{}} Propertyeditingminutes2Inputs */
/** @typedef {{}} Propertykeywords1Inputs */
/** @typedef {{}} Propertylasteditor2Inputs */
/** @typedef {{}} Propertymanager1Inputs */
/** @typedef {{}} Propertyprinted1Inputs */
/** @typedef {{}} Propertyprogram1Inputs */
/** @typedef {{}} Propertysubject1Inputs */
/** @typedef {{}} Propertytemplate1Inputs */
/** @typedef {{}} Propertytitle1Inputs */
/** @typedef {{}} Removeallfiles2Inputs */
/** @typedef {{}} Removefile1Inputs */
/** @typedef {{ name: NonNullable<unknown> }} Removenamedfile2Inputs */
/** @typedef {{}} Showonpage2Inputs */
/** @typedef {{}} Showpage1Inputs */
/** @typedef {{}} Startexplanation1Inputs */
/** @typedef {{}} Statechecking1Inputs */
/** @typedef {{}} Statenotchecked2Inputs */
/** @typedef {{}} Statenothingfound2Inputs */
/** @typedef {{}} SummaryInputs */
/** @typedef {{}} Titleattachedfiles2Inputs */
/** @typedef {{}} Titlecomments1Inputs */
/** @typedef {{}} Titledeletedtext2Inputs */
/** @typedef {{}} Titlehiddentext2Inputs */
/** @typedef {{}} Titleinsertedtext2Inputs */
/** @typedef {{}} Titlemovedtext2Inputs */
/** @typedef {{}} Titleproperties1Inputs */
/** @typedef {{}} Unnamedfile1Inputs */
import * as __en from "./en.js"
import * as __de from "./de.js"
/**
* | output |
* | --- |
* | "Add files" |
*
* @param {Addfiles1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const addfiles1 = /** @type {((inputs?: Addfiles1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Addfiles1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.addfiles1(inputs)
	return __en.addfiles1(inputs)
});
export { addfiles1 as "addFiles" }
/**
* | output |
* | --- |
* | "Everyone who gets the file gets these files too. Remove them in your PDF program if they are not meant for others." |
*
* @param {Adviceattachedfiles2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const adviceattachedfiles2 = /** @type {((inputs?: Adviceattachedfiles2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Adviceattachedfiles2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.adviceattachedfiles2(inputs)
	return __en.adviceattachedfiles2(inputs)
});
export { adviceattachedfiles2 as "adviceAttachedFiles" }
/**
* | output |
* | --- |
* | "Everyone who gets the file can read them. Delete them if they are not meant for others." |
*
* @param {Advicecomments1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicecomments1 = /** @type {((inputs?: Advicecomments1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicecomments1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicecomments1(inputs)
	return __en.advicecomments1(inputs)
});
export { advicecomments1 as "adviceComments" }
/**
* | output |
* | --- |
* | "The text is still in the file, and anyone can copy it out. Remove it in the original and create the file again." |
*
* @param {Advicecoveredtext2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicecoveredtext2 = /** @type {((inputs?: Advicecoveredtext2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicecoveredtext2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicecoveredtext2(inputs)
	return __en.advicecoveredtext2(inputs)
});
export { advicecoveredtext2 as "adviceCoveredText" }
/**
* | output |
* | --- |
* | "Word tracks the changes and keeps the text. Accept the changes in Word, then it is gone." |
*
* @param {Advicedeletedtext2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicedeletedtext2 = /** @type {((inputs?: Advicedeletedtext2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicedeletedtext2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicedeletedtext2(inputs)
	return __en.advicedeletedtext2(inputs)
});
export { advicedeletedtext2 as "adviceDeletedText" }
/**
* | output |
* | --- |
* | "Word doesn't show it, but everyone who gets the file can switch it on. Delete it if it is not meant for others." |
*
* @param {Advicehiddentext2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicehiddentext2 = /** @type {((inputs?: Advicehiddentext2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicehiddentext2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicehiddentext2(inputs)
	return __en.advicehiddentext2(inputs)
});
export { advicehiddentext2 as "adviceHiddenText" }
/**
* | output |
* | --- |
* | "Everyone who gets the file can look them up. To remove them, choose File, Info and then Check for Issues." |
*
* @param {Adviceofficeproperties2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const adviceofficeproperties2 = /** @type {((inputs?: Adviceofficeproperties2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Adviceofficeproperties2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.adviceofficeproperties2(inputs)
	return __en.adviceofficeproperties2(inputs)
});
export { adviceofficeproperties2 as "adviceOfficeProperties" }
/**
* | output |
* | --- |
* | "Everyone who gets the file can look them up. Your PDF program can remove them." |
*
* @param {Adviceproperties1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const adviceproperties1 = /** @type {((inputs?: Adviceproperties1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Adviceproperties1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.adviceproperties1(inputs)
	return __en.adviceproperties1(inputs)
});
export { adviceproperties1 as "adviceProperties" }
/**
* | output |
* | --- |
* | "The text is only marked. Apply the marks in your PDF program, then it is gone." |
*
* @param {Adviceredactionmark2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const adviceredactionmark2 = /** @type {((inputs?: Adviceredactionmark2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Adviceredactionmark2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.adviceredactionmark2(inputs)
	return __en.adviceredactionmark2(inputs)
});
export { adviceredactionmark2 as "adviceRedactionMark" }
/**
* | output |
* | --- |
* | "Everyone who gets the file can see this change and who made it. Accept the changes in Word, then nobody sees them." |
*
* @param {Advicetrackedtext2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicetrackedtext2 = /** @type {((inputs?: Advicetrackedtext2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicetrackedtext2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicetrackedtext2(inputs)
	return __en.advicetrackedtext2(inputs)
});
export { advicetrackedtext2 as "adviceTrackedText" }
/**
* | output |
* | --- |
* | "Findings" |
*
* @param {Backtofindings2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const backtofindings2 = /** @type {((inputs?: Backtofindings2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Backtofindings2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.backtofindings2(inputs)
	return __en.backtofindings2(inputs)
});
export { backtofindings2 as "backToFindings" }
/**
* | output |
* | --- |
* | "Check again" |
*
* @param {Checkagain1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkagain1 = /** @type {((inputs?: Checkagain1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkagain1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkagain1(inputs)
	return __en.checkagain1(inputs)
});
export { checkagain1 as "checkAgain" }
/**
* | output |
* | --- |
* | "Check all again" |
*
* @param {Checkallagain2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkallagain2 = /** @type {((inputs?: Checkallagain2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkallagain2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkallagain2(inputs)
	return __en.checkallagain2(inputs)
});
export { checkallagain2 as "checkAllAgain" }
/**
* | output |
* | --- |
* | "Attached files" |
*
* @param {Checkattachedfiles2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkattachedfiles2 = /** @type {((inputs?: Checkattachedfiles2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkattachedfiles2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkattachedfiles2(inputs)
	return __en.checkattachedfiles2(inputs)
});
export { checkattachedfiles2 as "checkAttachedFiles" }
/**
* | output |
* | --- |
* | "Comments" |
*
* @param {Checkcomments1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkcomments1 = /** @type {((inputs?: Checkcomments1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkcomments1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkcomments1(inputs)
	return __en.checkcomments1(inputs)
});
export { checkcomments1 as "checkComments" }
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
* | "Hidden text" |
*
* @param {Checkhiddentext2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkhiddentext2 = /** @type {((inputs?: Checkhiddentext2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkhiddentext2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkhiddentext2(inputs)
	return __en.checkhiddentext2(inputs)
});
export { checkhiddentext2 as "checkHiddenText" }
/**
* | output |
* | --- |
* | "Document properties" |
*
* @param {Checkproperties1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkproperties1 = /** @type {((inputs?: Checkproperties1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkproperties1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkproperties1(inputs)
	return __en.checkproperties1(inputs)
});
export { checkproperties1 as "checkProperties" }
/**
* | output |
* | --- |
* | "Tracked changes" |
*
* @param {Checktrackedchanges2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checktrackedchanges2 = /** @type {((inputs?: Checktrackedchanges2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checktrackedchanges2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checktrackedchanges2(inputs)
	return __en.checktrackedchanges2(inputs)
});
export { checktrackedchanges2 as "checkTrackedChanges" }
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
* | "Choose files" |
*
* @param {Choosefiles1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const choosefiles1 = /** @type {((inputs?: Choosefiles1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Choosefiles1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.choosefiles1(inputs)
	return __en.choosefiles1(inputs)
});
export { choosefiles1 as "chooseFiles" }
/**
* | output |
* | --- |
* | "By {author}" |
*
* @param {Commentby1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const commentby1 = /** @type {((inputs: Commentby1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Commentby1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.commentby1(inputs)
	return __en.commentby1(inputs)
});
export { commentby1 as "commentBy" }
/**
* | output |
* | --- |
* | "Copy" |
*
* @param {CopyInputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
export const copy = /** @type {((inputs?: CopyInputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<CopyInputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.copy(inputs)
	return __en.copy(inputs)
});
/**
* | countPlural | output |
* | --- | --- |
* | "one" | "{count} file" |
* | "other" | "{count} files" |
*
* @param {Countfiles1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const countfiles1 = /** @type {((inputs: Countfiles1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Countfiles1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.countfiles1(inputs)
	return __en.countfiles1(inputs)
});
export { countfiles1 as "countFiles" }
/**
* | countPlural | output |
* | --- | --- |
* | "one" | "{count} finding" |
* | "other" | "{count} findings" |
*
* @param {Countfindings1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const countfindings1 = /** @type {((inputs: Countfindings1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Countfindings1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.countfindings1(inputs)
	return __en.countfindings1(inputs)
});
export { countfindings1 as "countFindings" }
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
* | "Drawing the page" |
*
* @param {Drawingpage1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const drawingpage1 = /** @type {((inputs?: Drawingpage1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Drawingpage1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.drawingpage1(inputs)
	return __en.drawingpage1(inputs)
});
export { drawingpage1 as "drawingPage" }
/**
* | output |
* | --- |
* | "Drop to check" |
*
* @param {Droptocheck2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const droptocheck2 = /** @type {((inputs?: Droptocheck2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Droptocheck2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.droptocheck2(inputs)
	return __en.droptocheck2(inputs)
});
export { droptocheck2 as "dropToCheck" }
/**
* | output |
* | --- |
* | "Enlarge" |
*
* @param {EnlargeInputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
export const enlarge = /** @type {((inputs?: EnlargeInputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<EnlargeInputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.enlarge(inputs)
	return __en.enlarge(inputs)
});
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
* | "This file needs a password. Remove the password and check the file again." |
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
* | "Another program uses this file. Close it there and check the file again." |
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
* | "This file unpacks to more than 500 MB, so it was not checked. Be careful with it if you got it from someone else." |
*
* @param {Failureunpackstoolarge3Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const failureunpackstoolarge3 = /** @type {((inputs?: Failureunpackstoolarge3Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Failureunpackstoolarge3Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.failureunpackstoolarge3(inputs)
	return __en.failureunpackstoolarge3(inputs)
});
export { failureunpackstoolarge3 as "failureUnpacksTooLarge" }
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
* | "Fit to width" |
*
* @param {Fittowidth2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const fittowidth2 = /** @type {((inputs?: Fittowidth2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Fittowidth2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.fittowidth2(inputs)
	return __en.fittowidth2(inputs)
});
export { fittowidth2 as "fitToWidth" }
/**
* | output |
* | --- |
* | "Files inside the file" |
*
* @param {Gapembeddedfiles2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const gapembeddedfiles2 = /** @type {((inputs?: Gapembeddedfiles2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Gapembeddedfiles2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.gapembeddedfiles2(inputs)
	return __en.gapembeddedfiles2(inputs)
});
export { gapembeddedfiles2 as "gapEmbeddedFiles" }
/**
* | output |
* | --- |
* | "Findings after the first 1000" |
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
* | "Damaged document properties" |
*
* @param {Gapunreadableproperties2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const gapunreadableproperties2 = /** @type {((inputs?: Gapunreadableproperties2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Gapunreadableproperties2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.gapunreadableproperties2(inputs)
	return __en.gapunreadableproperties2(inputs)
});
export { gapunreadableproperties2 as "gapUnreadableProperties" }
/**
* | output |
* | --- |
* | "Del" |
*
* @param {Keydelete1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const keydelete1 = /** @type {((inputs?: Keydelete1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Keydelete1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.keydelete1(inputs)
	return __en.keydelete1(inputs)
});
export { keydelete1 as "keyDelete" }
/**
* | output |
* | --- |
* | "PDF document" |
*
* @param {Kindpdf1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const kindpdf1 = /** @type {((inputs?: Kindpdf1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Kindpdf1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.kindpdf1(inputs)
	return __en.kindpdf1(inputs)
});
export { kindpdf1 as "kindPdf" }
/**
* | output |
* | --- |
* | "Word document" |
*
* @param {Kindword1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const kindword1 = /** @type {((inputs?: Kindword1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Kindword1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.kindword1(inputs)
	return __en.kindword1(inputs)
});
export { kindword1 as "kindWord" }
/**
* | output |
* | --- |
* | "Next page" |
*
* @param {Nextpage1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const nextpage1 = /** @type {((inputs?: Nextpage1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Nextpage1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.nextpage1(inputs)
	return __en.nextpage1(inputs)
});
export { nextpage1 as "nextPage" }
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
* | "or drop them on this window" |
*
* @param {Ordrop1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const ordrop1 = /** @type {((inputs?: Ordrop1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Ordrop1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.ordrop1(inputs)
	return __en.ordrop1(inputs)
});
export { ordrop1 as "orDrop" }
/**
* | output |
* | --- |
* | "Share Check could not draw this page. Check the file again to see why." |
*
* @param {Pagefailed1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const pagefailed1 = /** @type {((inputs?: Pagefailed1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Pagefailed1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.pagefailed1(inputs)
	return __en.pagefailed1(inputs)
});
export { pagefailed1 as "pageFailed" }
/**
* | output |
* | --- |
* | "Page {page} of {pageCount}" |
*
* @param {Pageof1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const pageof1 = /** @type {((inputs: Pageof1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Pageof1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.pageof1(inputs)
	return __en.pageof1(inputs)
});
export { pageof1 as "pageOf" }
/**
* | output |
* | --- |
* | "Pages" |
*
* @param {PagesInputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
export const pages = /** @type {((inputs?: PagesInputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<PagesInputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.pages(inputs)
	return __en.pages(inputs)
});
/**
* | output |
* | --- |
* | "Picture of page {page}" |
*
* @param {Pictureofpage2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const pictureofpage2 = /** @type {((inputs: Pictureofpage2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Pictureofpage2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.pictureofpage2(inputs)
	return __en.pictureofpage2(inputs)
});
export { pictureofpage2 as "pictureOfPage" }
/**
* | output |
* | --- |
* | "Below “{heading}”" |
*
* @param {Placebelow1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placebelow1 = /** @type {((inputs: Placebelow1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placebelow1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placebelow1(inputs)
	return __en.placebelow1(inputs)
});
export { placebelow1 as "placeBelow" }
/**
* | output |
* | --- |
* | "Whole document" |
*
* @param {Placedocument1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placedocument1 = /** @type {((inputs?: Placedocument1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placedocument1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placedocument1(inputs)
	return __en.placedocument1(inputs)
});
export { placedocument1 as "placeDocument" }
/**
* | output |
* | --- |
* | "Endnotes, paragraph {number}" |
*
* @param {Placeendnotes1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placeendnotes1 = /** @type {((inputs: Placeendnotes1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placeendnotes1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placeendnotes1(inputs)
	return __en.placeendnotes1(inputs)
});
export { placeendnotes1 as "placeEndnotes" }
/**
* | output |
* | --- |
* | "Footer, paragraph {number}" |
*
* @param {Placefooter1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placefooter1 = /** @type {((inputs: Placefooter1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placefooter1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placefooter1(inputs)
	return __en.placefooter1(inputs)
});
export { placefooter1 as "placeFooter" }
/**
* | output |
* | --- |
* | "Footnotes, paragraph {number}" |
*
* @param {Placefootnotes1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placefootnotes1 = /** @type {((inputs: Placefootnotes1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placefootnotes1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placefootnotes1(inputs)
	return __en.placefootnotes1(inputs)
});
export { placefootnotes1 as "placeFootnotes" }
/**
* | output |
* | --- |
* | "Header, paragraph {number}" |
*
* @param {Placeheader1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placeheader1 = /** @type {((inputs: Placeheader1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placeheader1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placeheader1(inputs)
	return __en.placeheader1(inputs)
});
export { placeheader1 as "placeHeader" }
/**
* | output |
* | --- |
* | "{left} mm from the left, {top} mm from the top" |
*
* @param {Placeonpage2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placeonpage2 = /** @type {((inputs: Placeonpage2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placeonpage2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placeonpage2(inputs)
	return __en.placeonpage2(inputs)
});
export { placeonpage2 as "placeOnPage" }
/**
* | output |
* | --- |
* | "Page {page}" |
*
* @param {Placepage1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placepage1 = /** @type {((inputs: Placepage1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placepage1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placepage1(inputs)
	return __en.placepage1(inputs)
});
export { placepage1 as "placePage" }
/**
* | output |
* | --- |
* | "Paragraph {number}" |
*
* @param {Placeparagraph1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placeparagraph1 = /** @type {((inputs: Placeparagraph1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placeparagraph1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placeparagraph1(inputs)
	return __en.placeparagraph1(inputs)
});
export { placeparagraph1 as "placeParagraph" }
/**
* | output |
* | --- |
* | "Previous page" |
*
* @param {Previouspage1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const previouspage1 = /** @type {((inputs?: Previouspage1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Previouspage1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.previouspage1(inputs)
	return __en.previouspage1(inputs)
});
export { previouspage1 as "previousPage" }
/**
* | output |
* | --- |
* | "{files}, {found} with findings" |
*
* @param {Progressdone1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const progressdone1 = /** @type {((inputs: Progressdone1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Progressdone1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.progressdone1(inputs)
	return __en.progressdone1(inputs)
});
export { progressdone1 as "progressDone" }
/**
* | countPlural | output |
* | --- | --- |
* | "one" | "Checking {count} file" |
* | "other" | "Checking {count} files" |
*
* @param {Progressrunning1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const progressrunning1 = /** @type {((inputs: Progressrunning1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Progressrunning1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.progressrunning1(inputs)
	return __en.progressrunning1(inputs)
});
export { progressrunning1 as "progressRunning" }
/**
* | output |
* | --- |
* | "Author" |
*
* @param {Propertyauthor1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertyauthor1 = /** @type {((inputs?: Propertyauthor1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertyauthor1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertyauthor1(inputs)
	return __en.propertyauthor1(inputs)
});
export { propertyauthor1 as "propertyAuthor" }
/**
* | output |
* | --- |
* | "Category" |
*
* @param {Propertycategory1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertycategory1 = /** @type {((inputs?: Propertycategory1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertycategory1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertycategory1(inputs)
	return __en.propertycategory1(inputs)
});
export { propertycategory1 as "propertyCategory" }
/**
* | output |
* | --- |
* | "Changed" |
*
* @param {Propertychanged1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertychanged1 = /** @type {((inputs?: Propertychanged1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertychanged1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertychanged1(inputs)
	return __en.propertychanged1(inputs)
});
export { propertychanged1 as "propertyChanged" }
/**
* | output |
* | --- |
* | "Company" |
*
* @param {Propertycompany1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertycompany1 = /** @type {((inputs?: Propertycompany1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertycompany1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertycompany1(inputs)
	return __en.propertycompany1(inputs)
});
export { propertycompany1 as "propertyCompany" }
/**
* | output |
* | --- |
* | "Created" |
*
* @param {Propertycreated1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertycreated1 = /** @type {((inputs?: Propertycreated1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertycreated1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertycreated1(inputs)
	return __en.propertycreated1(inputs)
});
export { propertycreated1 as "propertyCreated" }
/**
* | output |
* | --- |
* | "Description" |
*
* @param {Propertydescription1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertydescription1 = /** @type {((inputs?: Propertydescription1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertydescription1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertydescription1(inputs)
	return __en.propertydescription1(inputs)
});
export { propertydescription1 as "propertyDescription" }
/**
* | output |
* | --- |
* | "Minutes of editing" |
*
* @param {Propertyeditingminutes2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertyeditingminutes2 = /** @type {((inputs?: Propertyeditingminutes2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertyeditingminutes2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertyeditingminutes2(inputs)
	return __en.propertyeditingminutes2(inputs)
});
export { propertyeditingminutes2 as "propertyEditingMinutes" }
/**
* | output |
* | --- |
* | "Keywords" |
*
* @param {Propertykeywords1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertykeywords1 = /** @type {((inputs?: Propertykeywords1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertykeywords1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertykeywords1(inputs)
	return __en.propertykeywords1(inputs)
});
export { propertykeywords1 as "propertyKeywords" }
/**
* | output |
* | --- |
* | "Last changed by" |
*
* @param {Propertylasteditor2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertylasteditor2 = /** @type {((inputs?: Propertylasteditor2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertylasteditor2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertylasteditor2(inputs)
	return __en.propertylasteditor2(inputs)
});
export { propertylasteditor2 as "propertyLastEditor" }
/**
* | output |
* | --- |
* | "Manager" |
*
* @param {Propertymanager1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertymanager1 = /** @type {((inputs?: Propertymanager1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertymanager1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertymanager1(inputs)
	return __en.propertymanager1(inputs)
});
export { propertymanager1 as "propertyManager" }
/**
* | output |
* | --- |
* | "Last printed" |
*
* @param {Propertyprinted1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertyprinted1 = /** @type {((inputs?: Propertyprinted1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertyprinted1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertyprinted1(inputs)
	return __en.propertyprinted1(inputs)
});
export { propertyprinted1 as "propertyPrinted" }
/**
* | output |
* | --- |
* | "Program" |
*
* @param {Propertyprogram1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertyprogram1 = /** @type {((inputs?: Propertyprogram1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertyprogram1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertyprogram1(inputs)
	return __en.propertyprogram1(inputs)
});
export { propertyprogram1 as "propertyProgram" }
/**
* | output |
* | --- |
* | "Subject" |
*
* @param {Propertysubject1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertysubject1 = /** @type {((inputs?: Propertysubject1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertysubject1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertysubject1(inputs)
	return __en.propertysubject1(inputs)
});
export { propertysubject1 as "propertySubject" }
/**
* | output |
* | --- |
* | "Template" |
*
* @param {Propertytemplate1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertytemplate1 = /** @type {((inputs?: Propertytemplate1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertytemplate1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertytemplate1(inputs)
	return __en.propertytemplate1(inputs)
});
export { propertytemplate1 as "propertyTemplate" }
/**
* | output |
* | --- |
* | "Title" |
*
* @param {Propertytitle1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertytitle1 = /** @type {((inputs?: Propertytitle1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertytitle1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertytitle1(inputs)
	return __en.propertytitle1(inputs)
});
export { propertytitle1 as "propertyTitle" }
/**
* | output |
* | --- |
* | "Remove all from list" |
*
* @param {Removeallfiles2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const removeallfiles2 = /** @type {((inputs?: Removeallfiles2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Removeallfiles2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.removeallfiles2(inputs)
	return __en.removeallfiles2(inputs)
});
export { removeallfiles2 as "removeAllFiles" }
/**
* | output |
* | --- |
* | "Remove from list" |
*
* @param {Removefile1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const removefile1 = /** @type {((inputs?: Removefile1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Removefile1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.removefile1(inputs)
	return __en.removefile1(inputs)
});
export { removefile1 as "removeFile" }
/**
* | output |
* | --- |
* | "Remove {name} from list" |
*
* @param {Removenamedfile2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const removenamedfile2 = /** @type {((inputs: Removenamedfile2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Removenamedfile2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.removenamedfile2(inputs)
	return __en.removenamedfile2(inputs)
});
export { removenamedfile2 as "removeNamedFile" }
/**
* | output |
* | --- |
* | "Show on the page" |
*
* @param {Showonpage2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const showonpage2 = /** @type {((inputs?: Showonpage2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Showonpage2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.showonpage2(inputs)
	return __en.showonpage2(inputs)
});
export { showonpage2 as "showOnPage" }
/**
* | output |
* | --- |
* | "Show page" |
*
* @param {Showpage1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const showpage1 = /** @type {((inputs?: Showpage1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Showpage1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.showpage1(inputs)
	return __en.showpage1(inputs)
});
export { showpage1 as "showPage" }
/**
* | output |
* | --- |
* | "Share Check looks for things that are still in a PDF or Word file although nobody sees them. It only reads the file, on this computer." |
*
* @param {Startexplanation1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const startexplanation1 = /** @type {((inputs?: Startexplanation1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Startexplanation1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.startexplanation1(inputs)
	return __en.startexplanation1(inputs)
});
export { startexplanation1 as "startExplanation" }
/**
* | output |
* | --- |
* | "Checking" |
*
* @param {Statechecking1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const statechecking1 = /** @type {((inputs?: Statechecking1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Statechecking1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.statechecking1(inputs)
	return __en.statechecking1(inputs)
});
export { statechecking1 as "stateChecking" }
/**
* | output |
* | --- |
* | "Not checked" |
*
* @param {Statenotchecked2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const statenotchecked2 = /** @type {((inputs?: Statenotchecked2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Statenotchecked2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.statenotchecked2(inputs)
	return __en.statenotchecked2(inputs)
});
export { statenotchecked2 as "stateNotChecked" }
/**
* | output |
* | --- |
* | "Nothing found" |
*
* @param {Statenothingfound2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const statenothingfound2 = /** @type {((inputs?: Statenothingfound2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Statenothingfound2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.statenothingfound2(inputs)
	return __en.statenothingfound2(inputs)
});
export { statenothingfound2 as "stateNothingFound" }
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
/**
* | output |
* | --- |
* | "Attached files" |
*
* @param {Titleattachedfiles2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titleattachedfiles2 = /** @type {((inputs?: Titleattachedfiles2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titleattachedfiles2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titleattachedfiles2(inputs)
	return __en.titleattachedfiles2(inputs)
});
export { titleattachedfiles2 as "titleAttachedFiles" }
/**
* | output |
* | --- |
* | "Comments" |
*
* @param {Titlecomments1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlecomments1 = /** @type {((inputs?: Titlecomments1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlecomments1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlecomments1(inputs)
	return __en.titlecomments1(inputs)
});
export { titlecomments1 as "titleComments" }
/**
* | output |
* | --- |
* | "Deleted text that is still there" |
*
* @param {Titledeletedtext2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titledeletedtext2 = /** @type {((inputs?: Titledeletedtext2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titledeletedtext2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titledeletedtext2(inputs)
	return __en.titledeletedtext2(inputs)
});
export { titledeletedtext2 as "titleDeletedText" }
/**
* | output |
* | --- |
* | "Hidden text" |
*
* @param {Titlehiddentext2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlehiddentext2 = /** @type {((inputs?: Titlehiddentext2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlehiddentext2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlehiddentext2(inputs)
	return __en.titlehiddentext2(inputs)
});
export { titlehiddentext2 as "titleHiddenText" }
/**
* | output |
* | --- |
* | "Added text" |
*
* @param {Titleinsertedtext2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titleinsertedtext2 = /** @type {((inputs?: Titleinsertedtext2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titleinsertedtext2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titleinsertedtext2(inputs)
	return __en.titleinsertedtext2(inputs)
});
export { titleinsertedtext2 as "titleInsertedText" }
/**
* | output |
* | --- |
* | "Moved text" |
*
* @param {Titlemovedtext2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlemovedtext2 = /** @type {((inputs?: Titlemovedtext2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlemovedtext2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlemovedtext2(inputs)
	return __en.titlemovedtext2(inputs)
});
export { titlemovedtext2 as "titleMovedText" }
/**
* | output |
* | --- |
* | "Document properties" |
*
* @param {Titleproperties1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titleproperties1 = /** @type {((inputs?: Titleproperties1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titleproperties1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titleproperties1(inputs)
	return __en.titleproperties1(inputs)
});
export { titleproperties1 as "titleProperties" }
/**
* | output |
* | --- |
* | "A file without a name" |
*
* @param {Unnamedfile1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const unnamedfile1 = /** @type {((inputs?: Unnamedfile1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Unnamedfile1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.unnamedfile1(inputs)
	return __en.unnamedfile1(inputs)
});
export { unnamedfile1 as "unnamedFile" }