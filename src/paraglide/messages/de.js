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
	return /** @type {LocalizedString} */ (`Verdeckter Text`)
};

export const checked = /** @type {(inputs: CheckedInputs) => LocalizedString} */ (i) => {
	return /** @type {LocalizedString} */ (`Geprüft: ${i?.checks}`)
};

export const checking = /** @type {(inputs: CheckingInputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Wird geprüft.`)
};

export const coverdarkshape2 = /** @type {(inputs: Coverdarkshape2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Text unter einem dunklen Balken`)
};

export const coverimage1 = /** @type {(inputs: Coverimage1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Text unter einem Bild`)
};

export const coverlightshape2 = /** @type {(inputs: Coverlightshape2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Text unter einer hellen Fläche`)
};

export const coverredactionmark2 = /** @type {(inputs: Coverredactionmark2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Text, der zum Schwärzen markiert, aber noch da ist`)
};

export const coversamecolor2 = /** @type {(inputs: Coversamecolor2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Text in der Farbe seines Hintergrunds`)
};

export const drophere1 = /** @type {(inputs: Drophere1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Dateien hier ablegen.`)
};

export const failuredamaged1 = /** @type {(inputs: Failuredamaged1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Diese Datei ist beschädigt, deshalb wurde nichts darin geprüft. Um eine neue Kopie bitten.`)
};

export const failureencrypted1 = /** @type {(inputs: Failureencrypted1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Diese Datei ist mit einem Passwort geschützt. Das Passwort entfernen und die Datei erneut hinzufügen.`)
};

export const failurefolder1 = /** @type {(inputs: Failurefolder1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Das ist ein Ordner. Öffnen und die Dateien darin hinzufügen.`)
};

export const failureinuse2 = /** @type {(inputs: Failureinuse2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Ein anderes Programm verwendet diese Datei. Dort schließen und die Datei erneut hinzufügen.`)
};

export const failureinternal1 = /** @type {(inputs: Failureinternal1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Share Check hat bei dieser Datei einen Fehler gemacht. Ihre Prüfung ist nicht vollständig.`)
};

export const failurenoaccess2 = /** @type {(inputs: Failurenoaccess2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Für diese Datei fehlt die Berechtigung. Beim Besitzer nachfragen oder sie in einen eigenen Ordner kopieren.`)
};

export const failurenotfound2 = /** @type {(inputs: Failurenotfound2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Diese Datei ist nicht mehr da. Nachsehen, wo sie liegt, und sie erneut hinzufügen.`)
};

export const failurestopped1 = /** @type {(inputs: Failurestopped1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Die Prüfung brach vorzeitig ab. Diese Datei ist nicht geprüft. Vielleicht ist sie beschädigt oder braucht zu viel Speicher.`)
};

export const failuretimedout2 = /** @type {(inputs: Failuretimedout2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Die Prüfung dauerte länger als eine Minute und wurde beendet. Diese Datei ist nicht geprüft.`)
};

export const failuretoolarge2 = /** @type {(inputs: Failuretoolarge2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Diese Datei ist größer als 500 MB und wurde deshalb nicht geprüft.`)
};

export const failureunreadable1 = /** @type {(inputs: Failureunreadable1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Windows konnte diese Datei nicht lesen. Auf diesen Computer kopieren und die Kopie hinzufügen.`)
};

export const failureunsupported1 = /** @type {(inputs: Failureunsupported1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Share Check kann Dateien dieser Art nicht prüfen.`)
};

export const files = /** @type {(inputs: FilesInputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Dateien`)
};

export const findingonpage2 = /** @type {(inputs: Findingonpage2Inputs) => LocalizedString} */ (i) => {
	return /** @type {LocalizedString} */ (`${i?.problem}, Seite ${i?.page}, ${i?.left} mm von links, ${i?.top} mm von oben`)
};

export const findings = /** @type {(inputs: FindingsInputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Funde`)
};

export const gapfurtherfindings2 = /** @type {(inputs: Gapfurtherfindings2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Weitere Funde nach den 1000, die angezeigt werden`)
};

export const gaphiddenlayers2 = /** @type {(inputs: Gaphiddenlayers2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Ausgeblendete Ebenen`)
};

export const gaptextinimages3 = /** @type {(inputs: Gaptextinimages3Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Text in Bildern`)
};

export const gapunreadablefonts2 = /** @type {(inputs: Gapunreadablefonts2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Text in einer Schrift, die nicht lesbar ist`)
};

export const notchecked1 = /** @type {(inputs: Notchecked1Inputs) => LocalizedString} */ (i) => {
	return /** @type {LocalizedString} */ (`Nicht geprüft: ${i?.gaps}`)
};

export const nothingfound1 = /** @type {(inputs: Nothingfound1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`In dem, was geprüft wurde, wurde nichts gefunden.`)
};

export const openlog1 = /** @type {(inputs: Openlog1Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Protokoll öffnen`)
};

export const openlogfailed2 = /** @type {(inputs: Openlogfailed2Inputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Das Protokoll konnte nicht geöffnet werden.`)
};

export const summary = /** @type {(inputs: SummaryInputs) => LocalizedString} */ () => {
	return /** @type {LocalizedString} */ (`Zeigt, was eine Datei verraten würde, bevor sie verschickt wird.`)
};