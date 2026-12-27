/* eslint-disable */
import { getLocale, experimentalStaticLocale } from "../runtime.js"

/** @typedef {import('../runtime.js').LocalizedString} LocalizedString */
/** @typedef {{}} Addfiles1Inputs */
/** @typedef {{}} Adviceattachedfiles2Inputs */
/** @typedef {{}} Adviceauthorization1Inputs */
/** @typedef {{}} Advicecomments1Inputs */
/** @typedef {{}} Advicecookies1Inputs */
/** @typedef {{}} Advicecoveredtext2Inputs */
/** @typedef {{}} Advicedeletedtext2Inputs */
/** @typedef {{}} Adviceexternallinks2Inputs */
/** @typedef {{}} Adviceexternallinksonslides4Inputs */
/** @typedef {{}} Advicefilesinside2Inputs */
/** @typedef {{}} Advicehiddencells2Inputs */
/** @typedef {{}} Advicehiddenlayers2Inputs */
/** @typedef {{}} Advicehiddenobjects2Inputs */
/** @typedef {{}} Advicehiddensheets2Inputs */
/** @typedef {{}} Advicehiddenslides2Inputs */
/** @typedef {{}} Advicehiddentext2Inputs */
/** @typedef {{}} Advicelocation1Inputs */
/** @typedef {{}} Advicelocationinside2Inputs */
/** @typedef {{}} Adviceobjectsbesideslide3Inputs */
/** @typedef {{}} Adviceofficeproperties2Inputs */
/** @typedef {{}} Advicepasswords1Inputs */
/** @typedef {{}} Advicepersonaldata2Inputs */
/** @typedef {{}} Advicephotoproperties2Inputs */
/** @typedef {{}} Adviceprivatekeys2Inputs */
/** @typedef {{}} Adviceproperties1Inputs */
/** @typedef {{}} Advicepropertiesinside2Inputs */
/** @typedef {{}} Adviceredactionmark2Inputs */
/** @typedef {{}} Advicespeakernotes2Inputs */
/** @typedef {{}} Advicetokens1Inputs */
/** @typedef {{}} Advicetrackedtext2Inputs */
/** @typedef {{}} Adviceveryhiddensheets3Inputs */
/** @typedef {{}} Backtofindings2Inputs */
/** @typedef {{}} Checkagain1Inputs */
/** @typedef {{}} Checkallagain2Inputs */
/** @typedef {{}} Checkattachedfiles2Inputs */
/** @typedef {{}} Checkcomments1Inputs */
/** @typedef {{}} Checkcoveredtext2Inputs */
/** @typedef {{}} Checkembeddedfiles2Inputs */
/** @typedef {{}} Checkexternallinks2Inputs */
/** @typedef {{}} Checkhiddencells2Inputs */
/** @typedef {{}} Checkhiddenlayers2Inputs */
/** @typedef {{}} Checkhiddenobjects2Inputs */
/** @typedef {{}} Checkhiddensheets2Inputs */
/** @typedef {{}} Checkhiddenslides2Inputs */
/** @typedef {{}} Checkhiddentext2Inputs */
/** @typedef {{}} Checklocation1Inputs */
/** @typedef {{}} Checkpersonaldata2Inputs */
/** @typedef {{}} Checkproperties1Inputs */
/** @typedef {{}} Checksecrets1Inputs */
/** @typedef {{}} Checkspeakernotes2Inputs */
/** @typedef {{}} Checktrackedchanges2Inputs */
/** @typedef {{ checks: NonNullable<unknown> }} CheckedInputs */
/** @typedef {{}} Choosefiles1Inputs */
/** @typedef {{ author: NonNullable<unknown> }} Commentby1Inputs */
/** @typedef {{}} CoordinatesInputs */
/** @typedef {{}} CopyInputs */
/** @typedef {{}} Copyresult1Inputs */
/** @typedef {{ count: NonNullable<unknown> }} Countfiles1Inputs */
/** @typedef {{ count: NonNullable<unknown> }} Countfindings1Inputs */
/** @typedef {{}} Coverdarkshape2Inputs */
/** @typedef {{}} Coverimage1Inputs */
/** @typedef {{}} Coverlightshape2Inputs */
/** @typedef {{}} Coverredactionmark2Inputs */
/** @typedef {{}} Coversamecolor2Inputs */
/** @typedef {{}} Drawingpage1Inputs */
/** @typedef {{}} Droptocheck2Inputs */
/** @typedef {{}} Emptysheet1Inputs */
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
/** @typedef {{ count: NonNullable<unknown> }} Furtherplaces1Inputs */
/** @typedef {{}} Gapcontactdata2Inputs */
/** @typedef {{}} Gapdatabehindimage3Inputs */
/** @typedef {{}} Gapdataconnections2Inputs */
/** @typedef {{}} Gapembeddedfiles2Inputs */
/** @typedef {{}} Gapencodedcontent2Inputs */
/** @typedef {{}} Gapfurtherfindings2Inputs */
/** @typedef {{}} Gaphiddenlayers2Inputs */
/** @typedef {{}} Gapmakernotes2Inputs */
/** @typedef {{}} Gappersonaldata2Inputs */
/** @typedef {{}} Gappivotdata2Inputs */
/** @typedef {{}} Gappressdata2Inputs */
/** @typedef {{}} Gappreview1Inputs */
/** @typedef {{}} Gaptextinimages3Inputs */
/** @typedef {{}} Gapunreadablefonts2Inputs */
/** @typedef {{}} Gapunreadableproperties2Inputs */
/** @typedef {{ name: NonNullable<unknown> }} Hiddenlayer1Inputs */
/** @typedef {{}} Hidesecret1Inputs */
/** @typedef {{}} Keydelete1Inputs */
/** @typedef {{}} Kindexcel1Inputs */
/** @typedef {{}} Kindimage1Inputs */
/** @typedef {{}} Kindpdf1Inputs */
/** @typedef {{}} Kindpowerpoint2Inputs */
/** @typedef {{}} Kindtext1Inputs */
/** @typedef {{}} Kindwebrequests2Inputs */
/** @typedef {{}} Kindword1Inputs */
/** @typedef {{}} LanguageInputs */
/** @typedef {{}} Languageofwindows2Inputs */
/** @typedef {{}} Layerwithouttext2Inputs */
/** @typedef {{}} Nextpage1Inputs */
/** @typedef {{ gaps: NonNullable<unknown> }} Notchecked1Inputs */
/** @typedef {{}} Nothingfound1Inputs */
/** @typedef {{}} Objectwithouttext2Inputs */
/** @typedef {{}} Openlog1Inputs */
/** @typedef {{}} Openlogfailed2Inputs */
/** @typedef {{}} Ordrop1Inputs */
/** @typedef {{}} Pagefailed1Inputs */
/** @typedef {{ page: NonNullable<unknown>, pageCount: NonNullable<unknown> }} Pageof1Inputs */
/** @typedef {{}} PagesInputs */
/** @typedef {{}} Partaddress1Inputs */
/** @typedef {{}} Partmessages1Inputs */
/** @typedef {{}} Partrequestbody2Inputs */
/** @typedef {{}} Partrequestheaders2Inputs */
/** @typedef {{}} Partresponsebody2Inputs */
/** @typedef {{}} Partresponseheaders2Inputs */
/** @typedef {{ page: NonNullable<unknown> }} Pictureofpage2Inputs */
/** @typedef {{ heading: NonNullable<unknown> }} Placebelow1Inputs */
/** @typedef {{ column: NonNullable<unknown> }} Placecolumn1Inputs */
/** @typedef {{}} Placedocument1Inputs */
/** @typedef {{ number: NonNullable<unknown> }} Placeendnotes1Inputs */
/** @typedef {{ number: NonNullable<unknown> }} Placefooter1Inputs */
/** @typedef {{ number: NonNullable<unknown> }} Placefootnotes1Inputs */
/** @typedef {{ number: NonNullable<unknown> }} Placeheader1Inputs */
/** @typedef {{ file: NonNullable<unknown> }} Placeinside1Inputs */
/** @typedef {{ file: NonNullable<unknown>, holder: NonNullable<unknown> }} Placeinsideat2Inputs */
/** @typedef {{ line: NonNullable<unknown> }} Placeline1Inputs */
/** @typedef {{ left: NonNullable<unknown>, top: NonNullable<unknown> }} Placeonpage2Inputs */
/** @typedef {{ page: NonNullable<unknown> }} Placepage1Inputs */
/** @typedef {{ number: NonNullable<unknown> }} Placeparagraph1Inputs */
/** @typedef {{ number: NonNullable<unknown>, part: NonNullable<unknown> }} Placerequest1Inputs */
/** @typedef {{ name: NonNullable<unknown> }} Placesheet1Inputs */
/** @typedef {{ number: NonNullable<unknown> }} Placeslide1Inputs */
/** @typedef {{}} Previouspage1Inputs */
/** @typedef {{ files: NonNullable<unknown>, found: NonNullable<unknown> }} Progressdone1Inputs */
/** @typedef {{ count: NonNullable<unknown> }} Progressrunning1Inputs */
/** @typedef {{}} Propertyauthor1Inputs */
/** @typedef {{}} Propertycamera1Inputs */
/** @typedef {{}} Propertycameraowner2Inputs */
/** @typedef {{}} Propertycategory1Inputs */
/** @typedef {{}} Propertychanged1Inputs */
/** @typedef {{}} Propertycompany1Inputs */
/** @typedef {{}} Propertycomputer1Inputs */
/** @typedef {{}} Propertycopyright1Inputs */
/** @typedef {{}} Propertycreated1Inputs */
/** @typedef {{}} Propertydescription1Inputs */
/** @typedef {{}} Propertyeditingminutes2Inputs */
/** @typedef {{}} Propertyfolder1Inputs */
/** @typedef {{}} Propertykeywords1Inputs */
/** @typedef {{}} Propertylasteditor2Inputs */
/** @typedef {{}} Propertylens1Inputs */
/** @typedef {{}} Propertymanager1Inputs */
/** @typedef {{}} Propertyplacename2Inputs */
/** @typedef {{}} Propertyprinted1Inputs */
/** @typedef {{}} Propertyprogram1Inputs */
/** @typedef {{}} Propertyserialnumber2Inputs */
/** @typedef {{}} Propertysubject1Inputs */
/** @typedef {{}} Propertytaken1Inputs */
/** @typedef {{}} Propertytemplate1Inputs */
/** @typedef {{}} Propertytitle1Inputs */
/** @typedef {{}} Removeallfiles2Inputs */
/** @typedef {{}} Removefile1Inputs */
/** @typedef {{ name: NonNullable<unknown> }} Removenamedfile2Inputs */
/** @typedef {{}} Resultcopied1Inputs */
/** @typedef {{}} Searchpersonaldata2Inputs */
/** @typedef {{}} Searchpersonaldataexplanation3Inputs */
/** @typedef {{}} Showonpage2Inputs */
/** @typedef {{}} Showpage1Inputs */
/** @typedef {{}} Showsecret1Inputs */
/** @typedef {{ title: NonNullable<unknown> }} Slidetitle1Inputs */
/** @typedef {{}} Slidewithouttext2Inputs */
/** @typedef {{}} Startexplanation1Inputs */
/** @typedef {{}} Statechecking1Inputs */
/** @typedef {{}} Statenotchecked2Inputs */
/** @typedef {{}} Statenothingfound2Inputs */
/** @typedef {{}} SummaryInputs */
/** @typedef {{}} Titleaccountnumbers2Inputs */
/** @typedef {{}} Titleattachedfiles2Inputs */
/** @typedef {{}} Titleauthorization1Inputs */
/** @typedef {{}} Titlecomments1Inputs */
/** @typedef {{}} Titlecookies1Inputs */
/** @typedef {{}} Titledeletedtext2Inputs */
/** @typedef {{}} Titleemailaddresses2Inputs */
/** @typedef {{}} Titleexternallinks2Inputs */
/** @typedef {{}} Titlefilesinside2Inputs */
/** @typedef {{}} Titlehiddencolumns2Inputs */
/** @typedef {{}} Titlehiddenlayers2Inputs */
/** @typedef {{}} Titlehiddenobjects2Inputs */
/** @typedef {{}} Titlehiddenrows2Inputs */
/** @typedef {{}} Titlehiddensheets2Inputs */
/** @typedef {{}} Titlehiddenslides2Inputs */
/** @typedef {{}} Titlehiddentext2Inputs */
/** @typedef {{}} Titleinsertedtext2Inputs */
/** @typedef {{}} Titlelocation1Inputs */
/** @typedef {{}} Titlemovedtext2Inputs */
/** @typedef {{}} Titleobjectsbesideslide3Inputs */
/** @typedef {{}} Titlepasswords1Inputs */
/** @typedef {{}} Titlephonenumbers2Inputs */
/** @typedef {{}} Titleprivatekeys2Inputs */
/** @typedef {{}} Titleproperties1Inputs */
/** @typedef {{}} Titlepropertiesinside2Inputs */
/** @typedef {{}} Titlespeakernotes2Inputs */
/** @typedef {{}} Titletokens1Inputs */
/** @typedef {{}} Titleveryhiddensheets3Inputs */
/** @typedef {{ count: NonNullable<unknown> }} Uncountedplaces1Inputs */
/** @typedef {{}} Unnamedfile1Inputs */
/** @typedef {{}} Unnamedphoto1Inputs */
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
* | "They prove who sent a request, so others can send requests in the same name. Replace them in the file." |
*
* @param {Adviceauthorization1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const adviceauthorization1 = /** @type {((inputs?: Adviceauthorization1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Adviceauthorization1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.adviceauthorization1(inputs)
	return __en.adviceauthorization1(inputs)
});
export { adviceauthorization1 as "adviceAuthorization" }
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
* | "A cookie can keep someone signed in, so others can use the website in the same name. Replace the values, or sign out of the website before you send the file." |
*
* @param {Advicecookies1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicecookies1 = /** @type {((inputs?: Advicecookies1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicecookies1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicecookies1(inputs)
	return __en.advicecookies1(inputs)
});
export { advicecookies1 as "adviceCookies" }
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
* | "The path tells where the other file is, and Excel often keeps values from it. To remove a link, choose Data and then Edit Links." |
*
* @param {Adviceexternallinks2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const adviceexternallinks2 = /** @type {((inputs?: Adviceexternallinks2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Adviceexternallinks2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.adviceexternallinks2(inputs)
	return __en.adviceexternallinks2(inputs)
});
export { adviceexternallinks2 as "adviceExternalLinks" }
/**
* | output |
* | --- |
* | "The path tells where the other file is. Remove the link, or choose File, Info and then Edit Links to Files." |
*
* @param {Adviceexternallinksonslides4Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const adviceexternallinksonslides4 = /** @type {((inputs?: Adviceexternallinksonslides4Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Adviceexternallinksonslides4Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.adviceexternallinksonslides4(inputs)
	return __en.adviceexternallinksonslides4(inputs)
});
export { adviceexternallinksonslides4 as "adviceExternalLinksOnSlides" }
/**
* | output |
* | --- |
* | "Everyone who gets the file can open these too, also the parts that are not shown. Insert a picture of them instead." |
*
* @param {Advicefilesinside2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicefilesinside2 = /** @type {((inputs?: Advicefilesinside2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicefilesinside2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicefilesinside2(inputs)
	return __en.advicefilesinside2(inputs)
});
export { advicefilesinside2 as "adviceFilesInside" }
/**
* | output |
* | --- |
* | "Everyone who gets the file can show them again. Delete them if they are not meant for others." |
*
* @param {Advicehiddencells2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicehiddencells2 = /** @type {((inputs?: Advicehiddencells2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicehiddencells2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicehiddencells2(inputs)
	return __en.advicehiddencells2(inputs)
});
export { advicehiddencells2 as "adviceHiddenCells" }
/**
* | output |
* | --- |
* | "Everyone who gets the file can switch the layers on in a PDF program. Delete them in the original document and save it as a PDF again." |
*
* @param {Advicehiddenlayers2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicehiddenlayers2 = /** @type {((inputs?: Advicehiddenlayers2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicehiddenlayers2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicehiddenlayers2(inputs)
	return __en.advicehiddenlayers2(inputs)
});
export { advicehiddenlayers2 as "adviceHiddenLayers" }
/**
* | output |
* | --- |
* | "Everyone who gets the file can show them again. In PowerPoint, choose Home, Select and then Selection Pane to see and delete them." |
*
* @param {Advicehiddenobjects2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicehiddenobjects2 = /** @type {((inputs?: Advicehiddenobjects2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicehiddenobjects2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicehiddenobjects2(inputs)
	return __en.advicehiddenobjects2(inputs)
});
export { advicehiddenobjects2 as "adviceHiddenObjects" }
/**
* | output |
* | --- |
* | "Everyone who gets the file can show them again. Delete the sheet, or copy what you want to send to a new file." |
*
* @param {Advicehiddensheets2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicehiddensheets2 = /** @type {((inputs?: Advicehiddensheets2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicehiddensheets2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicehiddensheets2(inputs)
	return __en.advicehiddensheets2(inputs)
});
export { advicehiddensheets2 as "adviceHiddenSheets" }
/**
* | output |
* | --- |
* | "The show leaves them out, but everyone who gets the file can see them. Delete them if they are not meant for others." |
*
* @param {Advicehiddenslides2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicehiddenslides2 = /** @type {((inputs?: Advicehiddenslides2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicehiddenslides2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicehiddenslides2(inputs)
	return __en.advicehiddenslides2(inputs)
});
export { advicehiddenslides2 as "adviceHiddenSlides" }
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
* | "The coordinates can lead to a home or a workplace. In Explorer, open Properties, then Details, and choose Remove Properties and Personal Information." |
*
* @param {Advicelocation1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicelocation1 = /** @type {((inputs?: Advicelocation1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicelocation1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicelocation1(inputs)
	return __en.advicelocation1(inputs)
});
export { advicelocation1 as "adviceLocation" }
/**
* | output |
* | --- |
* | "The coordinates can lead to a home or a workplace. Remove them from the original photo and insert it again." |
*
* @param {Advicelocationinside2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicelocationinside2 = /** @type {((inputs?: Advicelocationinside2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicelocationinside2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicelocationinside2(inputs)
	return __en.advicelocationinside2(inputs)
});
export { advicelocationinside2 as "adviceLocationInside" }
/**
* | output |
* | --- |
* | "The show doesn't have them, but everyone who opens the file sees them next to the slide. Delete them if they are not meant for others." |
*
* @param {Adviceobjectsbesideslide3Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const adviceobjectsbesideslide3 = /** @type {((inputs?: Adviceobjectsbesideslide3Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Adviceobjectsbesideslide3Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.adviceobjectsbesideslide3(inputs)
	return __en.adviceobjectsbesideslide3(inputs)
});
export { adviceobjectsbesideslide3 as "adviceObjectsBesideSlide" }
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
* | "Everyone who gets the file can use them. Replace them in the file, for example with ***, and change them if someone got them already." |
*
* @param {Advicepasswords1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicepasswords1 = /** @type {((inputs?: Advicepasswords1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicepasswords1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicepasswords1(inputs)
	return __en.advicepasswords1(inputs)
});
export { advicepasswords1 as "advicePasswords" }
/**
* | output |
* | --- |
* | "Replace them if the receiver doesn't need to know them. Some may only look like such data." |
*
* @param {Advicepersonaldata2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicepersonaldata2 = /** @type {((inputs?: Advicepersonaldata2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicepersonaldata2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicepersonaldata2(inputs)
	return __en.advicepersonaldata2(inputs)
});
export { advicepersonaldata2 as "advicePersonalData" }
/**
* | output |
* | --- |
* | "Everyone who gets the file can look them up. In Explorer, open Properties, then Details, and choose Remove Properties and Personal Information." |
*
* @param {Advicephotoproperties2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicephotoproperties2 = /** @type {((inputs?: Advicephotoproperties2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicephotoproperties2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicephotoproperties2(inputs)
	return __en.advicephotoproperties2(inputs)
});
export { advicephotoproperties2 as "advicePhotoProperties" }
/**
* | output |
* | --- |
* | "Whoever has the key can act as its owner. Delete it from the file, and make a new one if someone got it already." |
*
* @param {Adviceprivatekeys2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const adviceprivatekeys2 = /** @type {((inputs?: Adviceprivatekeys2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Adviceprivatekeys2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.adviceprivatekeys2(inputs)
	return __en.adviceprivatekeys2(inputs)
});
export { adviceprivatekeys2 as "advicePrivateKeys" }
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
* | "Everyone who gets the file can look them up. Remove them from the original photo or file and insert it again." |
*
* @param {Advicepropertiesinside2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicepropertiesinside2 = /** @type {((inputs?: Advicepropertiesinside2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicepropertiesinside2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicepropertiesinside2(inputs)
	return __en.advicepropertiesinside2(inputs)
});
export { advicepropertiesinside2 as "advicePropertiesInside" }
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
* | "Everyone who gets the file can read them below the slides. To remove them all, choose File, Info and then Check for Issues." |
*
* @param {Advicespeakernotes2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicespeakernotes2 = /** @type {((inputs?: Advicespeakernotes2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicespeakernotes2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicespeakernotes2(inputs)
	return __en.advicespeakernotes2(inputs)
});
export { advicespeakernotes2 as "adviceSpeakerNotes" }
/**
* | output |
* | --- |
* | "Whoever has a token can use the service with it. Replace it in the file, and revoke it if someone got it already." |
*
* @param {Advicetokens1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const advicetokens1 = /** @type {((inputs?: Advicetokens1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Advicetokens1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.advicetokens1(inputs)
	return __en.advicetokens1(inputs)
});
export { advicetokens1 as "adviceTokens" }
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
* | "Excel doesn't even list these as hidden, but other programs show them. Copy what you want to send to a new file." |
*
* @param {Adviceveryhiddensheets3Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const adviceveryhiddensheets3 = /** @type {((inputs?: Adviceveryhiddensheets3Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Adviceveryhiddensheets3Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.adviceveryhiddensheets3(inputs)
	return __en.adviceveryhiddensheets3(inputs)
});
export { adviceveryhiddensheets3 as "adviceVeryHiddenSheets" }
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
* | "Photos and files inside" |
*
* @param {Checkembeddedfiles2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkembeddedfiles2 = /** @type {((inputs?: Checkembeddedfiles2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkembeddedfiles2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkembeddedfiles2(inputs)
	return __en.checkembeddedfiles2(inputs)
});
export { checkembeddedfiles2 as "checkEmbeddedFiles" }
/**
* | output |
* | --- |
* | "Links to other files" |
*
* @param {Checkexternallinks2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkexternallinks2 = /** @type {((inputs?: Checkexternallinks2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkexternallinks2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkexternallinks2(inputs)
	return __en.checkexternallinks2(inputs)
});
export { checkexternallinks2 as "checkExternalLinks" }
/**
* | output |
* | --- |
* | "Hidden rows and columns" |
*
* @param {Checkhiddencells2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkhiddencells2 = /** @type {((inputs?: Checkhiddencells2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkhiddencells2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkhiddencells2(inputs)
	return __en.checkhiddencells2(inputs)
});
export { checkhiddencells2 as "checkHiddenCells" }
/**
* | output |
* | --- |
* | "Hidden layers" |
*
* @param {Checkhiddenlayers2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkhiddenlayers2 = /** @type {((inputs?: Checkhiddenlayers2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkhiddenlayers2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkhiddenlayers2(inputs)
	return __en.checkhiddenlayers2(inputs)
});
export { checkhiddenlayers2 as "checkHiddenLayers" }
/**
* | output |
* | --- |
* | "Hidden objects and objects beside a slide" |
*
* @param {Checkhiddenobjects2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkhiddenobjects2 = /** @type {((inputs?: Checkhiddenobjects2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkhiddenobjects2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkhiddenobjects2(inputs)
	return __en.checkhiddenobjects2(inputs)
});
export { checkhiddenobjects2 as "checkHiddenObjects" }
/**
* | output |
* | --- |
* | "Hidden sheets" |
*
* @param {Checkhiddensheets2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkhiddensheets2 = /** @type {((inputs?: Checkhiddensheets2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkhiddensheets2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkhiddensheets2(inputs)
	return __en.checkhiddensheets2(inputs)
});
export { checkhiddensheets2 as "checkHiddenSheets" }
/**
* | output |
* | --- |
* | "Hidden slides" |
*
* @param {Checkhiddenslides2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkhiddenslides2 = /** @type {((inputs?: Checkhiddenslides2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkhiddenslides2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkhiddenslides2(inputs)
	return __en.checkhiddenslides2(inputs)
});
export { checkhiddenslides2 as "checkHiddenSlides" }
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
* | "Location" |
*
* @param {Checklocation1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checklocation1 = /** @type {((inputs?: Checklocation1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checklocation1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checklocation1(inputs)
	return __en.checklocation1(inputs)
});
export { checklocation1 as "checkLocation" }
/**
* | output |
* | --- |
* | "Email addresses, phone numbers and account numbers" |
*
* @param {Checkpersonaldata2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkpersonaldata2 = /** @type {((inputs?: Checkpersonaldata2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkpersonaldata2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkpersonaldata2(inputs)
	return __en.checkpersonaldata2(inputs)
});
export { checkpersonaldata2 as "checkPersonalData" }
/**
* | output |
* | --- |
* | "Properties" |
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
* | "Passwords, tokens, cookies, authorization headers and private keys" |
*
* @param {Checksecrets1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checksecrets1 = /** @type {((inputs?: Checksecrets1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checksecrets1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checksecrets1(inputs)
	return __en.checksecrets1(inputs)
});
export { checksecrets1 as "checkSecrets" }
/**
* | output |
* | --- |
* | "Speaker notes" |
*
* @param {Checkspeakernotes2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const checkspeakernotes2 = /** @type {((inputs?: Checkspeakernotes2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Checkspeakernotes2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.checkspeakernotes2(inputs)
	return __en.checkspeakernotes2(inputs)
});
export { checkspeakernotes2 as "checkSpeakerNotes" }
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
* | "Coordinates" |
*
* @param {CoordinatesInputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
export const coordinates = /** @type {((inputs?: CoordinatesInputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<CoordinatesInputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.coordinates(inputs)
	return __en.coordinates(inputs)
});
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
* | output |
* | --- |
* | "Copy result" |
*
* @param {Copyresult1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const copyresult1 = /** @type {((inputs?: Copyresult1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Copyresult1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.copyresult1(inputs)
	return __en.copyresult1(inputs)
});
export { copyresult1 as "copyResult" }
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
* | "An empty sheet" |
*
* @param {Emptysheet1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const emptysheet1 = /** @type {((inputs?: Emptysheet1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Emptysheet1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.emptysheet1(inputs)
	return __en.emptysheet1(inputs)
});
export { emptysheet1 as "emptySheet" }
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
* | countPlural | output |
* | --- | --- |
* | "one" | "{count} further place" |
* | "other" | "{count} further places" |
*
* @param {Furtherplaces1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const furtherplaces1 = /** @type {((inputs: Furtherplaces1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Furtherplaces1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.furtherplaces1(inputs)
	return __en.furtherplaces1(inputs)
});
export { furtherplaces1 as "furtherPlaces" }
/**
* | output |
* | --- |
* | "Email addresses, phone numbers and account numbers (switched off)" |
*
* @param {Gapcontactdata2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const gapcontactdata2 = /** @type {((inputs?: Gapcontactdata2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Gapcontactdata2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.gapcontactdata2(inputs)
	return __en.gapcontactdata2(inputs)
});
export { gapcontactdata2 as "gapContactData" }
/**
* | output |
* | --- |
* | "Data after the end of the image, such as a video" |
*
* @param {Gapdatabehindimage3Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const gapdatabehindimage3 = /** @type {((inputs?: Gapdatabehindimage3Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Gapdatabehindimage3Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.gapdatabehindimage3(inputs)
	return __en.gapdatabehindimage3(inputs)
});
export { gapdatabehindimage3 as "gapDataBehindImage" }
/**
* | output |
* | --- |
* | "Connections to databases" |
*
* @param {Gapdataconnections2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const gapdataconnections2 = /** @type {((inputs?: Gapdataconnections2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Gapdataconnections2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.gapdataconnections2(inputs)
	return __en.gapdataconnections2(inputs)
});
export { gapdataconnections2 as "gapDataConnections" }
/**
* | output |
* | --- |
* | "Some files inside, such as videos" |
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
* | "Contents that are written in Base64" |
*
* @param {Gapencodedcontent2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const gapencodedcontent2 = /** @type {((inputs?: Gapencodedcontent2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Gapencodedcontent2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.gapencodedcontent2(inputs)
	return __en.gapencodedcontent2(inputs)
});
export { gapencodedcontent2 as "gapEncodedContent" }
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
* | "Layers that depend on other layers or could not be read" |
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
* | "Notes that only the camera maker can read" |
*
* @param {Gapmakernotes2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const gapmakernotes2 = /** @type {((inputs?: Gapmakernotes2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Gapmakernotes2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.gapmakernotes2(inputs)
	return __en.gapmakernotes2(inputs)
});
export { gapmakernotes2 as "gapMakerNotes" }
/**
* | output |
* | --- |
* | "Names, addresses and other data about people" |
*
* @param {Gappersonaldata2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const gappersonaldata2 = /** @type {((inputs?: Gappersonaldata2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Gappersonaldata2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.gappersonaldata2(inputs)
	return __en.gappersonaldata2(inputs)
});
export { gappersonaldata2 as "gapPersonalData" }
/**
* | output |
* | --- |
* | "Data behind pivot tables" |
*
* @param {Gappivotdata2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const gappivotdata2 = /** @type {((inputs?: Gappivotdata2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Gappivotdata2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.gappivotdata2(inputs)
	return __en.gappivotdata2(inputs)
});
export { gappivotdata2 as "gapPivotData" }
/**
* | output |
* | --- |
* | "Data for the press (IPTC)" |
*
* @param {Gappressdata2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const gappressdata2 = /** @type {((inputs?: Gappressdata2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Gappressdata2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.gappressdata2(inputs)
	return __en.gappressdata2(inputs)
});
export { gappressdata2 as "gapPressData" }
/**
* | output |
* | --- |
* | "The small preview picture in the file" |
*
* @param {Gappreview1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const gappreview1 = /** @type {((inputs?: Gappreview1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Gappreview1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.gappreview1(inputs)
	return __en.gappreview1(inputs)
});
export { gappreview1 as "gapPreview" }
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
* | "Damaged properties" |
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
* | "Layer: {name}" |
*
* @param {Hiddenlayer1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const hiddenlayer1 = /** @type {((inputs: Hiddenlayer1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Hiddenlayer1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.hiddenlayer1(inputs)
	return __en.hiddenlayer1(inputs)
});
export { hiddenlayer1 as "hiddenLayer" }
/**
* | output |
* | --- |
* | "Hide secret" |
*
* @param {Hidesecret1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const hidesecret1 = /** @type {((inputs?: Hidesecret1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Hidesecret1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.hidesecret1(inputs)
	return __en.hidesecret1(inputs)
});
export { hidesecret1 as "hideSecret" }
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
* | "Excel workbook" |
*
* @param {Kindexcel1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const kindexcel1 = /** @type {((inputs?: Kindexcel1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Kindexcel1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.kindexcel1(inputs)
	return __en.kindexcel1(inputs)
});
export { kindexcel1 as "kindExcel" }
/**
* | output |
* | --- |
* | "Image" |
*
* @param {Kindimage1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const kindimage1 = /** @type {((inputs?: Kindimage1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Kindimage1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.kindimage1(inputs)
	return __en.kindimage1(inputs)
});
export { kindimage1 as "kindImage" }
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
* | "PowerPoint presentation" |
*
* @param {Kindpowerpoint2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const kindpowerpoint2 = /** @type {((inputs?: Kindpowerpoint2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Kindpowerpoint2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.kindpowerpoint2(inputs)
	return __en.kindpowerpoint2(inputs)
});
export { kindpowerpoint2 as "kindPowerPoint" }
/**
* | output |
* | --- |
* | "Log or other text" |
*
* @param {Kindtext1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const kindtext1 = /** @type {((inputs?: Kindtext1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Kindtext1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.kindtext1(inputs)
	return __en.kindtext1(inputs)
});
export { kindtext1 as "kindText" }
/**
* | output |
* | --- |
* | "Recorded web requests (HAR)" |
*
* @param {Kindwebrequests2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const kindwebrequests2 = /** @type {((inputs?: Kindwebrequests2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Kindwebrequests2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.kindwebrequests2(inputs)
	return __en.kindwebrequests2(inputs)
});
export { kindwebrequests2 as "kindWebRequests" }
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
* | "Language" |
*
* @param {LanguageInputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
export const language = /** @type {((inputs?: LanguageInputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<LanguageInputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.language(inputs)
	return __en.language(inputs)
});
/**
* | output |
* | --- |
* | "As in Windows" |
*
* @param {Languageofwindows2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const languageofwindows2 = /** @type {((inputs?: Languageofwindows2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Languageofwindows2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.languageofwindows2(inputs)
	return __en.languageofwindows2(inputs)
});
export { languageofwindows2 as "languageOfWindows" }
/**
* | output |
* | --- |
* | "An image without readable text" |
*
* @param {Layerwithouttext2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const layerwithouttext2 = /** @type {((inputs?: Layerwithouttext2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Layerwithouttext2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.layerwithouttext2(inputs)
	return __en.layerwithouttext2(inputs)
});
export { layerwithouttext2 as "layerWithoutText" }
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
* | "An object without readable text" |
*
* @param {Objectwithouttext2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const objectwithouttext2 = /** @type {((inputs?: Objectwithouttext2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Objectwithouttext2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.objectwithouttext2(inputs)
	return __en.objectwithouttext2(inputs)
});
export { objectwithouttext2 as "objectWithoutText" }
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
* | "address" |
*
* @param {Partaddress1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const partaddress1 = /** @type {((inputs?: Partaddress1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Partaddress1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.partaddress1(inputs)
	return __en.partaddress1(inputs)
});
export { partaddress1 as "partAddress" }
/**
* | output |
* | --- |
* | "messages" |
*
* @param {Partmessages1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const partmessages1 = /** @type {((inputs?: Partmessages1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Partmessages1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.partmessages1(inputs)
	return __en.partmessages1(inputs)
});
export { partmessages1 as "partMessages" }
/**
* | output |
* | --- |
* | "sent content" |
*
* @param {Partrequestbody2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const partrequestbody2 = /** @type {((inputs?: Partrequestbody2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Partrequestbody2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.partrequestbody2(inputs)
	return __en.partrequestbody2(inputs)
});
export { partrequestbody2 as "partRequestBody" }
/**
* | output |
* | --- |
* | "sent headers" |
*
* @param {Partrequestheaders2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const partrequestheaders2 = /** @type {((inputs?: Partrequestheaders2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Partrequestheaders2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.partrequestheaders2(inputs)
	return __en.partrequestheaders2(inputs)
});
export { partrequestheaders2 as "partRequestHeaders" }
/**
* | output |
* | --- |
* | "content of the answer" |
*
* @param {Partresponsebody2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const partresponsebody2 = /** @type {((inputs?: Partresponsebody2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Partresponsebody2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.partresponsebody2(inputs)
	return __en.partresponsebody2(inputs)
});
export { partresponsebody2 as "partResponseBody" }
/**
* | output |
* | --- |
* | "headers of the answer" |
*
* @param {Partresponseheaders2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const partresponseheaders2 = /** @type {((inputs?: Partresponseheaders2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Partresponseheaders2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.partresponseheaders2(inputs)
	return __en.partresponseheaders2(inputs)
});
export { partresponseheaders2 as "partResponseHeaders" }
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
* | "Column {column}" |
*
* @param {Placecolumn1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placecolumn1 = /** @type {((inputs: Placecolumn1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placecolumn1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placecolumn1(inputs)
	return __en.placecolumn1(inputs)
});
export { placecolumn1 as "placeColumn" }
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
* | "In {file}" |
*
* @param {Placeinside1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placeinside1 = /** @type {((inputs: Placeinside1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placeinside1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placeinside1(inputs)
	return __en.placeinside1(inputs)
});
export { placeinside1 as "placeInside" }
/**
* | output |
* | --- |
* | "In {file}, {holder}" |
*
* @param {Placeinsideat2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placeinsideat2 = /** @type {((inputs: Placeinsideat2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placeinsideat2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placeinsideat2(inputs)
	return __en.placeinsideat2(inputs)
});
export { placeinsideat2 as "placeInsideAt" }
/**
* | output |
* | --- |
* | "Line {line}" |
*
* @param {Placeline1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placeline1 = /** @type {((inputs: Placeline1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placeline1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placeline1(inputs)
	return __en.placeline1(inputs)
});
export { placeline1 as "placeLine" }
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
* | "Request {number}, {part}" |
*
* @param {Placerequest1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placerequest1 = /** @type {((inputs: Placerequest1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placerequest1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placerequest1(inputs)
	return __en.placerequest1(inputs)
});
export { placerequest1 as "placeRequest" }
/**
* | output |
* | --- |
* | "Sheet “{name}”" |
*
* @param {Placesheet1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placesheet1 = /** @type {((inputs: Placesheet1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placesheet1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placesheet1(inputs)
	return __en.placesheet1(inputs)
});
export { placesheet1 as "placeSheet" }
/**
* | output |
* | --- |
* | "Slide {number}" |
*
* @param {Placeslide1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const placeslide1 = /** @type {((inputs: Placeslide1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Placeslide1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.placeslide1(inputs)
	return __en.placeslide1(inputs)
});
export { placeslide1 as "placeSlide" }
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
* | "Camera" |
*
* @param {Propertycamera1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertycamera1 = /** @type {((inputs?: Propertycamera1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertycamera1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertycamera1(inputs)
	return __en.propertycamera1(inputs)
});
export { propertycamera1 as "propertyCamera" }
/**
* | output |
* | --- |
* | "Owner of the camera" |
*
* @param {Propertycameraowner2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertycameraowner2 = /** @type {((inputs?: Propertycameraowner2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertycameraowner2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertycameraowner2(inputs)
	return __en.propertycameraowner2(inputs)
});
export { propertycameraowner2 as "propertyCameraOwner" }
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
* | "Computer" |
*
* @param {Propertycomputer1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertycomputer1 = /** @type {((inputs?: Propertycomputer1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertycomputer1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertycomputer1(inputs)
	return __en.propertycomputer1(inputs)
});
export { propertycomputer1 as "propertyComputer" }
/**
* | output |
* | --- |
* | "Copyright" |
*
* @param {Propertycopyright1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertycopyright1 = /** @type {((inputs?: Propertycopyright1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertycopyright1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertycopyright1(inputs)
	return __en.propertycopyright1(inputs)
});
export { propertycopyright1 as "propertyCopyright" }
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
* | "Saved in" |
*
* @param {Propertyfolder1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertyfolder1 = /** @type {((inputs?: Propertyfolder1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertyfolder1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertyfolder1(inputs)
	return __en.propertyfolder1(inputs)
});
export { propertyfolder1 as "propertyFolder" }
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
* | "Lens" |
*
* @param {Propertylens1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertylens1 = /** @type {((inputs?: Propertylens1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertylens1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertylens1(inputs)
	return __en.propertylens1(inputs)
});
export { propertylens1 as "propertyLens" }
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
* | "Place" |
*
* @param {Propertyplacename2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertyplacename2 = /** @type {((inputs?: Propertyplacename2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertyplacename2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertyplacename2(inputs)
	return __en.propertyplacename2(inputs)
});
export { propertyplacename2 as "propertyPlaceName" }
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
* | "Serial number of camera or lens" |
*
* @param {Propertyserialnumber2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertyserialnumber2 = /** @type {((inputs?: Propertyserialnumber2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertyserialnumber2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertyserialnumber2(inputs)
	return __en.propertyserialnumber2(inputs)
});
export { propertyserialnumber2 as "propertySerialNumber" }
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
* | "Taken" |
*
* @param {Propertytaken1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const propertytaken1 = /** @type {((inputs?: Propertytaken1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Propertytaken1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.propertytaken1(inputs)
	return __en.propertytaken1(inputs)
});
export { propertytaken1 as "propertyTaken" }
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
* | "Copied" |
*
* @param {Resultcopied1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const resultcopied1 = /** @type {((inputs?: Resultcopied1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Resultcopied1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.resultcopied1(inputs)
	return __en.resultcopied1(inputs)
});
export { resultcopied1 as "resultCopied" }
/**
* | output |
* | --- |
* | "Personal data in logs" |
*
* @param {Searchpersonaldata2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const searchpersonaldata2 = /** @type {((inputs?: Searchpersonaldata2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Searchpersonaldata2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.searchpersonaldata2(inputs)
	return __en.searchpersonaldata2(inputs)
});
export { searchpersonaldata2 as "searchPersonalData" }
/**
* | output |
* | --- |
* | "Also looks for email addresses, phone numbers and account numbers in logs and other texts. Some findings may be something else." |
*
* @param {Searchpersonaldataexplanation3Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const searchpersonaldataexplanation3 = /** @type {((inputs?: Searchpersonaldataexplanation3Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Searchpersonaldataexplanation3Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.searchpersonaldataexplanation3(inputs)
	return __en.searchpersonaldataexplanation3(inputs)
});
export { searchpersonaldataexplanation3 as "searchPersonalDataExplanation" }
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
* | "Show secret" |
*
* @param {Showsecret1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const showsecret1 = /** @type {((inputs?: Showsecret1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Showsecret1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.showsecret1(inputs)
	return __en.showsecret1(inputs)
});
export { showsecret1 as "showSecret" }
/**
* | output |
* | --- |
* | "“{title}”" |
*
* @param {Slidetitle1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const slidetitle1 = /** @type {((inputs: Slidetitle1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Slidetitle1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.slidetitle1(inputs)
	return __en.slidetitle1(inputs)
});
export { slidetitle1 as "slideTitle" }
/**
* | output |
* | --- |
* | "A slide without readable text" |
*
* @param {Slidewithouttext2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const slidewithouttext2 = /** @type {((inputs?: Slidewithouttext2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Slidewithouttext2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.slidewithouttext2(inputs)
	return __en.slidewithouttext2(inputs)
});
export { slidewithouttext2 as "slideWithoutText" }
/**
* | output |
* | --- |
* | "Share Check looks for things that are still in documents and photos although nobody sees them, and for passwords and other secrets in logs. It only reads the..." |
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
* | "Account numbers (IBAN)" |
*
* @param {Titleaccountnumbers2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titleaccountnumbers2 = /** @type {((inputs?: Titleaccountnumbers2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titleaccountnumbers2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titleaccountnumbers2(inputs)
	return __en.titleaccountnumbers2(inputs)
});
export { titleaccountnumbers2 as "titleAccountNumbers" }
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
* | "Authorization headers" |
*
* @param {Titleauthorization1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titleauthorization1 = /** @type {((inputs?: Titleauthorization1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titleauthorization1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titleauthorization1(inputs)
	return __en.titleauthorization1(inputs)
});
export { titleauthorization1 as "titleAuthorization" }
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
* | "Cookies" |
*
* @param {Titlecookies1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlecookies1 = /** @type {((inputs?: Titlecookies1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlecookies1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlecookies1(inputs)
	return __en.titlecookies1(inputs)
});
export { titlecookies1 as "titleCookies" }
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
* | "Email addresses" |
*
* @param {Titleemailaddresses2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titleemailaddresses2 = /** @type {((inputs?: Titleemailaddresses2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titleemailaddresses2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titleemailaddresses2(inputs)
	return __en.titleemailaddresses2(inputs)
});
export { titleemailaddresses2 as "titleEmailAddresses" }
/**
* | output |
* | --- |
* | "Links to other files" |
*
* @param {Titleexternallinks2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titleexternallinks2 = /** @type {((inputs?: Titleexternallinks2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titleexternallinks2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titleexternallinks2(inputs)
	return __en.titleexternallinks2(inputs)
});
export { titleexternallinks2 as "titleExternalLinks" }
/**
* | output |
* | --- |
* | "Files inside" |
*
* @param {Titlefilesinside2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlefilesinside2 = /** @type {((inputs?: Titlefilesinside2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlefilesinside2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlefilesinside2(inputs)
	return __en.titlefilesinside2(inputs)
});
export { titlefilesinside2 as "titleFilesInside" }
/**
* | output |
* | --- |
* | "Hidden columns" |
*
* @param {Titlehiddencolumns2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlehiddencolumns2 = /** @type {((inputs?: Titlehiddencolumns2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlehiddencolumns2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlehiddencolumns2(inputs)
	return __en.titlehiddencolumns2(inputs)
});
export { titlehiddencolumns2 as "titleHiddenColumns" }
/**
* | output |
* | --- |
* | "Hidden layers" |
*
* @param {Titlehiddenlayers2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlehiddenlayers2 = /** @type {((inputs?: Titlehiddenlayers2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlehiddenlayers2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlehiddenlayers2(inputs)
	return __en.titlehiddenlayers2(inputs)
});
export { titlehiddenlayers2 as "titleHiddenLayers" }
/**
* | output |
* | --- |
* | "Hidden objects on slides" |
*
* @param {Titlehiddenobjects2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlehiddenobjects2 = /** @type {((inputs?: Titlehiddenobjects2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlehiddenobjects2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlehiddenobjects2(inputs)
	return __en.titlehiddenobjects2(inputs)
});
export { titlehiddenobjects2 as "titleHiddenObjects" }
/**
* | output |
* | --- |
* | "Hidden rows" |
*
* @param {Titlehiddenrows2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlehiddenrows2 = /** @type {((inputs?: Titlehiddenrows2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlehiddenrows2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlehiddenrows2(inputs)
	return __en.titlehiddenrows2(inputs)
});
export { titlehiddenrows2 as "titleHiddenRows" }
/**
* | output |
* | --- |
* | "Hidden sheets" |
*
* @param {Titlehiddensheets2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlehiddensheets2 = /** @type {((inputs?: Titlehiddensheets2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlehiddensheets2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlehiddensheets2(inputs)
	return __en.titlehiddensheets2(inputs)
});
export { titlehiddensheets2 as "titleHiddenSheets" }
/**
* | output |
* | --- |
* | "Hidden slides" |
*
* @param {Titlehiddenslides2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlehiddenslides2 = /** @type {((inputs?: Titlehiddenslides2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlehiddenslides2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlehiddenslides2(inputs)
	return __en.titlehiddenslides2(inputs)
});
export { titlehiddenslides2 as "titleHiddenSlides" }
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
* | "Place where it was taken" |
*
* @param {Titlelocation1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlelocation1 = /** @type {((inputs?: Titlelocation1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlelocation1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlelocation1(inputs)
	return __en.titlelocation1(inputs)
});
export { titlelocation1 as "titleLocation" }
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
* | "Objects beside a slide" |
*
* @param {Titleobjectsbesideslide3Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titleobjectsbesideslide3 = /** @type {((inputs?: Titleobjectsbesideslide3Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titleobjectsbesideslide3Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titleobjectsbesideslide3(inputs)
	return __en.titleobjectsbesideslide3(inputs)
});
export { titleobjectsbesideslide3 as "titleObjectsBesideSlide" }
/**
* | output |
* | --- |
* | "Passwords" |
*
* @param {Titlepasswords1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlepasswords1 = /** @type {((inputs?: Titlepasswords1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlepasswords1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlepasswords1(inputs)
	return __en.titlepasswords1(inputs)
});
export { titlepasswords1 as "titlePasswords" }
/**
* | output |
* | --- |
* | "Phone numbers" |
*
* @param {Titlephonenumbers2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlephonenumbers2 = /** @type {((inputs?: Titlephonenumbers2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlephonenumbers2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlephonenumbers2(inputs)
	return __en.titlephonenumbers2(inputs)
});
export { titlephonenumbers2 as "titlePhoneNumbers" }
/**
* | output |
* | --- |
* | "Private keys" |
*
* @param {Titleprivatekeys2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titleprivatekeys2 = /** @type {((inputs?: Titleprivatekeys2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titleprivatekeys2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titleprivatekeys2(inputs)
	return __en.titleprivatekeys2(inputs)
});
export { titleprivatekeys2 as "titlePrivateKeys" }
/**
* | output |
* | --- |
* | "Properties" |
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
* | "Properties of photos and files inside" |
*
* @param {Titlepropertiesinside2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlepropertiesinside2 = /** @type {((inputs?: Titlepropertiesinside2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlepropertiesinside2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlepropertiesinside2(inputs)
	return __en.titlepropertiesinside2(inputs)
});
export { titlepropertiesinside2 as "titlePropertiesInside" }
/**
* | output |
* | --- |
* | "Speaker notes" |
*
* @param {Titlespeakernotes2Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titlespeakernotes2 = /** @type {((inputs?: Titlespeakernotes2Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titlespeakernotes2Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titlespeakernotes2(inputs)
	return __en.titlespeakernotes2(inputs)
});
export { titlespeakernotes2 as "titleSpeakerNotes" }
/**
* | output |
* | --- |
* | "Tokens and keys for services" |
*
* @param {Titletokens1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titletokens1 = /** @type {((inputs?: Titletokens1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titletokens1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titletokens1(inputs)
	return __en.titletokens1(inputs)
});
export { titletokens1 as "titleTokens" }
/**
* | output |
* | --- |
* | "Sheets that Excel keeps secret" |
*
* @param {Titleveryhiddensheets3Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const titleveryhiddensheets3 = /** @type {((inputs?: Titleveryhiddensheets3Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Titleveryhiddensheets3Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.titleveryhiddensheets3(inputs)
	return __en.titleveryhiddensheets3(inputs)
});
export { titleveryhiddensheets3 as "titleVeryHiddenSheets" }
/**
* | output |
* | --- |
* | "and {count} more" |
*
* @param {Uncountedplaces1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const uncountedplaces1 = /** @type {((inputs: Uncountedplaces1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Uncountedplaces1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.uncountedplaces1(inputs)
	return __en.uncountedplaces1(inputs)
});
export { uncountedplaces1 as "uncountedPlaces" }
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
/**
* | output |
* | --- |
* | "a photo" |
*
* @param {Unnamedphoto1Inputs} inputs
* @param {{ locale?: "en" | "de" }} options
* @returns {LocalizedString}
*/
const unnamedphoto1 = /** @type {((inputs?: Unnamedphoto1Inputs, options?: { locale?: "en" | "de" }) => LocalizedString) & import('../runtime.js').MessageMetadata<Unnamedphoto1Inputs, { locale?: "en" | "de" }, {}>} */ ((inputs = {}, options = {}) => {
	const locale = experimentalStaticLocale ?? options.locale ?? getLocale()
	if (locale === "de") return __de.unnamedphoto1(inputs)
	return __en.unnamedphoto1(inputs)
});
export { unnamedphoto1 as "unnamedPhoto" }