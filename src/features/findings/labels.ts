import type { ChangeKind } from "../../backend/generated/ChangeKind";
import type { CheckId } from "../../backend/generated/CheckId";
import type { Cover } from "../../backend/generated/Cover";
import type { FileKind } from "../../backend/generated/FileKind";
import type { Gap } from "../../backend/generated/Gap";
import type { PersonalDataKind } from "../../backend/generated/PersonalDataKind";
import type { Place } from "../../backend/generated/Place";
import type { PropertyName } from "../../backend/generated/PropertyName";
import type { RequestPart } from "../../backend/generated/RequestPart";
import type { SecretKind } from "../../backend/generated/SecretKind";
import type { TextPart } from "../../backend/generated/TextPart";
import { m } from "../../paraglide/messages";

/** Names each kind of file. */
export const FILE_KINDS: Readonly<Record<FileKind, () => string>> = {
  pdf: m.kindPdf,
  word: m.kindWord,
  excel: m.kindExcel,
  powerPoint: m.kindPowerPoint,
  image: m.kindImage,
  webRequests: m.kindWebRequests,
  text: m.kindText,
};

/** Says what each check looks for. */
export const CHECKS: Readonly<Record<CheckId, () => string>> = {
  coveredText: m.checkCoveredText,
  trackedChanges: m.checkTrackedChanges,
  hiddenText: m.checkHiddenText,
  hiddenLayers: m.checkHiddenLayers,
  hiddenSheets: m.checkHiddenSheets,
  hiddenCells: m.checkHiddenCells,
  hiddenSlides: m.checkHiddenSlides,
  hiddenObjects: m.checkHiddenObjects,
  speakerNotes: m.checkSpeakerNotes,
  location: m.checkLocation,
  externalLinks: m.checkExternalLinks,
  comments: m.checkComments,
  attachedFiles: m.checkAttachedFiles,
  embeddedFiles: m.checkEmbeddedFiles,
  properties: m.checkProperties,
  secrets: m.checkSecrets,
  personalData: m.checkPersonalData,
};

/** Says what was not checked. */
export const GAPS: Readonly<Record<Gap, () => string>> = {
  textInImages: m.gapTextInImages,
  hiddenLayers: m.gapHiddenLayers,
  embeddedFiles: m.gapEmbeddedFiles,
  pivotData: m.gapPivotData,
  dataConnections: m.gapDataConnections,
  dataBehindImage: m.gapDataBehindImage,
  preview: m.gapPreview,
  makerNotes: m.gapMakerNotes,
  pressData: m.gapPressData,
  contactData: m.gapContactData,
  personalData: m.gapPersonalData,
  encodedContent: m.gapEncodedContent,
  unreadableFonts: m.gapUnreadableFonts,
  unreadableProperties: m.gapUnreadableProperties,
  furtherFindings: m.gapFurtherFindings,
};

/** Says how to remove the properties of each kind of file. Texts have none. */
export const PROPERTY_ADVICE: Readonly<Record<FileKind, () => string>> = {
  pdf: m.adviceProperties,
  word: m.adviceOfficeProperties,
  excel: m.adviceOfficeProperties,
  powerPoint: m.adviceOfficeProperties,
  image: m.advicePhotoProperties,
  webRequests: m.adviceProperties,
  text: m.adviceProperties,
};

/** Says what a tracked change did, and what to do about it. */
export const CHANGES: Readonly<Record<ChangeKind, { title: () => string; advice: () => string }>> = {
  deleted: { title: m.titleDeletedText, advice: m.adviceDeletedText },
  inserted: { title: m.titleInsertedText, advice: m.adviceTrackedText },
  moved: { title: m.titleMovedText, advice: m.adviceTrackedText },
};

/** Says what hides text from people who look at the page. */
export const COVERS: Readonly<Record<Cover, () => string>> = {
  darkShape: m.coverDarkShape,
  lightShape: m.coverLightShape,
  image: m.coverImage,
  sameColor: m.coverSameColor,
  redactionMark: m.coverRedactionMark,
};

/** Says in which paragraph something is. */
export const TEXT_PARTS: Readonly<Record<TextPart, (place: { number: number }) => string>> = {
  body: m.placeParagraph,
  header: m.placeHeader,
  footer: m.placeFooter,
  footnotes: m.placeFootnotes,
  endnotes: m.placeEndnotes,
};

/** Says in which part of a web request something is. */
export const REQUEST_PARTS: Readonly<Record<RequestPart, () => string>> = {
  address: m.partAddress,
  requestHeaders: m.partRequestHeaders,
  requestBody: m.partRequestBody,
  responseHeaders: m.partResponseHeaders,
  responseBody: m.partResponseBody,
  messages: m.partMessages,
};

/** Says what a secret is for, and what to do about it. */
export const SECRETS: Readonly<Record<SecretKind, () => { title: string; advice: string }>> = {
  privateKey: () => ({ title: m.titlePrivateKeys(), advice: m.advicePrivateKeys() }),
  password: () => ({ title: m.titlePasswords(), advice: m.advicePasswords() }),
  authorization: () => ({ title: m.titleAuthorization(), advice: m.adviceAuthorization() }),
  token: () => ({ title: m.titleTokens(), advice: m.adviceTokens() }),
  cookie: () => ({ title: m.titleCookies(), advice: m.adviceCookies() }),
};

/** Names each kind of data about people. */
export const PERSONAL_DATA: Readonly<Record<PersonalDataKind, () => string>> = {
  emailAddress: m.titleEmailAddresses,
  phoneNumber: m.titlePhoneNumbers,
  accountNumber: m.titleAccountNumbers,
};

/** Names the properties that have the same meaning in every document. */
const PROPERTIES: Readonly<Record<Extract<PropertyName, string>, () => string>> = {
  author: m.propertyAuthor,
  lastEditor: m.propertyLastEditor,
  company: m.propertyCompany,
  manager: m.propertyManager,
  title: m.propertyTitle,
  subject: m.propertySubject,
  keywords: m.propertyKeywords,
  description: m.propertyDescription,
  category: m.propertyCategory,
  folder: m.propertyFolder,
  serialNumber: m.propertySerialNumber,
  cameraOwner: m.propertyCameraOwner,
  computer: m.propertyComputer,
  placeName: m.propertyPlaceName,
  camera: m.propertyCamera,
  lens: m.propertyLens,
  taken: m.propertyTaken,
  copyright: m.propertyCopyright,
  program: m.propertyProgram,
  template: m.propertyTemplate,
  editingMinutes: m.propertyEditingMinutes,
  created: m.propertyCreated,
  changed: m.propertyChanged,
  printed: m.propertyPrinted,
};

/**
 * Names a property of a document.
 *
 * @param name - What the property tells.
 * @returns A word of the app, or the name that the file gives it.
 */
export function propertyLabel(name: PropertyName): string {
  return typeof name === "string" ? PROPERTIES[name]() : name.custom;
}

/**
 * Says where a file is that is inside another one.
 *
 * @param place - A place inside a file.
 * @returns Its file and where this file is, in a few words.
 */
export function insideLabel({ file, holder }: Extract<Place, { kind: "inside" }>): string {
  const name = file ?? m.unnamedPhoto();
  const outer = shortPlace(holder);
  return outer ? m.placeInsideAt({ file: name, holder: outer }) : m.placeInside({ file: name });
}

/**
 * Says where a file is shown.
 *
 * @param place - Its place.
 * @returns A few words, or nothing when it belongs to the document as a whole.
 */
function shortPlace(place: Place): string | undefined {
  switch (place.kind) {
    case "page":
      return m.placePage({ page: place.page });
    case "paragraph":
      return TEXT_PARTS[place.part]({ number: place.number });
    case "sheet":
      return m.placeSheet({ name: place.name });
    case "slide":
      return m.placeSlide({ number: place.number });
    default:
      return undefined;
  }
}
