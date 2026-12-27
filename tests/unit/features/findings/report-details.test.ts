import { describe, expect, mock, test } from "bun:test";
import { fireEvent, render, within, type RenderResult } from "@testing-library/svelte";
import ReportDetails from "../../../../src/features/findings/ReportDetails.svelte";
import { Selection } from "../../../../src/features/findings/selection.svelte";
import type { RevealSecret } from "../../../../src/state/window-state";
import { attachedFile, comment, coveredText, property, secret } from "../../support/files";

describe("Given the report of a file", () => {
  describe("When it has findings with two problems", () => {
    test("Then they are in two groups, each with its texts and places", () => {
      const { getByRole, getAllByRole } = render(ReportDetails, {
        report: {
          fileKind: "pdf",
          pageCount: 2,
          findings: [
            coveredText("Erika Muster"),
            coveredText("Invented Street 1"),
            coveredText("Invented price", "image"),
          ],
          checked: ["coveredText"],
          notChecked: [],
        },
        selection: new Selection([]),
        revealSecret: mock(),
      });

      expect(getAllByRole("region").map((group) => group.getAttribute("aria-label"))).toEqual([
        "Text under a dark bar",
        "Text under an image",
      ]);
      const bars = within(getByRole("region", { name: "Text under a dark bar" }));
      expect(bars.getAllByRole("listitem").map((item) => item.querySelector("q")?.textContent)).toEqual([
        "Erika Muster",
        "Invented Street 1",
      ]);
      expect(bars.getAllByRole("listitem")[0]?.textContent).toContain("Page 2");
      expect(bars.getAllByRole("listitem")[0]?.textContent).toContain("49 mm from the left, 46 mm from the top");
    });
  });

  describe("When it has no finding", () => {
    test("Then it says so without calling the file safe", () => {
      const { container } = render(ReportDetails, {
        report: { fileKind: "pdf", pageCount: 2, findings: [], checked: ["coveredText"], notChecked: [] },
        selection: new Selection([]),
        revealSecret: mock(),
      });

      expect(container.textContent).toContain("Nothing found in what was checked.");
      expect(container.textContent).not.toMatch(/safe/i);
    });
  });

  describe("When the place of a finding is clicked", () => {
    test("Then this finding stands out, and its page is shown", async () => {
      const [first, second] = [coveredText("Erika Muster"), coveredText("Invented price", "image", 5)];
      const selection = new Selection([first, second]);
      const { getByRole } = render(ReportDetails, {
        report: { fileKind: "pdf", pageCount: 9, findings: [first, second], checked: [], notChecked: [] },
        selection,
        revealSecret: mock(),
      });
      expect(selection.page).toBe(2);

      await fireEvent.click(getByRole("button", { name: /Page 5/ }));

      expect(selection.page).toBe(5);
      expect(selection.finding).toEqual(second);
      expect(getByRole("button", { name: /Page 5/ }).getAttribute("aria-pressed")).toBe("true");
      expect(getByRole("button", { name: /Page 2/ }).getAttribute("aria-pressed")).toBe("false");
    });
  });

  describe("When it has a comment and attached files", () => {
    test("Then who wrote the comment is shown, and files say that they belong to the whole document", () => {
      const { getByRole } = render(ReportDetails, {
        report: {
          fileKind: "pdf",
          pageCount: 2,
          findings: [comment("Too expensive", "Erika Muster"), attachedFile("price.xlsx"), attachedFile(null)],
          checked: ["comments", "attachedFiles"],
          notChecked: [],
        },
        selection: new Selection([]),
        revealSecret: mock(),
      });

      expect(getByRole("region", { name: "Comments" }).textContent).toMatch(/Too expensive\s*By Erika Muster/);
      const files = within(getByRole("region", { name: "Attached files" }));
      expect(files.getAllByRole("listitem").map((item) => item.querySelector("q")?.textContent)).toEqual([
        "price.xlsx",
        "A file without a name",
      ]);
      expect(files.getAllByText("Whole document")).toHaveLength(2);
      expect(files.queryByRole("button")).toBeNull();
    });
  });

  describe("When it has properties of the document", () => {
    test("Then each says what it is, with the name from the file for unusual ones", () => {
      const { getByRole } = render(ReportDetails, {
        report: {
          fileKind: "pdf",
          pageCount: 2,
          findings: [
            property("author", "Erika Muster"),
            property("program", "Invented Writer 7"),
            property({ custom: "Project" }, "Bluebird"),
          ],
          checked: ["properties"],
          notChecked: [],
        },
        selection: new Selection([]),
        revealSecret: mock(),
      });

      const rows = within(getByRole("region", { name: "Properties" })).getAllByRole("listitem");
      expect(rows.map((row) => [row.querySelector("q")?.textContent, row.querySelector("p")?.textContent])).toEqual([
        ["Erika Muster", "Author"],
        ["Invented Writer 7", "Program"],
        ["Bluebird", "Project"],
      ]);
    });
  });

  describe("When a Word document has deleted and hidden text", () => {
    test("Then each has its own group, who changed it and the paragraph", () => {
      const place = {
        kind: "paragraph",
        part: "body",
        number: 12,
        heading: "Prices",
        excerpt: "It costs 1200",
      } as const;
      const { getByRole } = render(ReportDetails, {
        report: {
          fileKind: "word",
          pageCount: null,
          findings: [
            { kind: "trackedChange", change: "deleted", text: "900", author: "Erika Muster", severity: "high", place },
            {
              kind: "hiddenText",
              text: "We take 800",
              severity: "high",
              place: { ...place, heading: null, excerpt: null },
            },
          ],
          checked: ["trackedChanges", "hiddenText"],
          notChecked: [],
        },
        selection: new Selection([]),
        revealSecret: mock(),
      });

      expect(getByRole("region", { name: "Deleted text that is still there" }).textContent).toMatch(
        /900\s*By Erika Muster\s*Paragraph 12\s*Below “Prices”\s*It costs 1200/,
      );
      expect(getByRole("region", { name: "Hidden text" }).textContent).toMatch(/We take 800\s*Paragraph 12\s*$/);
    });
  });

  describe("When an Excel workbook has hidden sheets and rows", () => {
    test("Then each says on which sheet it is, and an empty sheet that it is empty", () => {
      const { getByRole } = render(ReportDetails, {
        report: {
          fileKind: "excel",
          pageCount: null,
          findings: [
            {
              kind: "hiddenCells",
              direction: "rows",
              text: "Discount | 7",
              severity: "high",
              place: { kind: "sheet", name: "Offer", cells: "5:9" },
            },
            {
              kind: "hiddenSheet",
              text: null,
              isVeryHidden: true,
              severity: "low",
              place: { kind: "sheet", name: "Table2", cells: null },
            },
          ],
          checked: ["hiddenSheets", "hiddenCells"],
          notChecked: ["pivotData"],
        },
        selection: new Selection([]),
        revealSecret: mock(),
      });

      expect(getByRole("region", { name: "Hidden rows" }).textContent).toMatch(/Discount \| 7\s*Sheet “Offer”\s*5:9/);
      expect(getByRole("region", { name: "Sheets that Excel keeps secret" }).textContent).toMatch(
        /An empty sheet\s*Sheet “Table2”/,
      );
    });
  });

  describe("When a PowerPoint presentation has hidden slides and objects", () => {
    test("Then each says on which slide it is, and an image that it has no text", () => {
      const place = { kind: "slide", number: 3, title: "Prices", object: null } as const;
      const { getByRole } = render(ReportDetails, {
        report: {
          fileKind: "powerPoint",
          pageCount: null,
          findings: [
            { kind: "hiddenSlide", text: "Margin 42", severity: "high", place },
            {
              kind: "hiddenObject",
              text: null,
              reason: "hidden",
              severity: "medium",
              place: { ...place, object: "Photo 5" },
            },
            {
              kind: "hiddenObject",
              text: "Ask Erika",
              reason: "besideSlide",
              severity: "medium",
              place: { ...place, title: null, object: "Box 2" },
            },
            { kind: "speakerNotes", text: "Never below 800", severity: "medium", place },
          ],
          checked: ["hiddenSlides", "hiddenObjects", "speakerNotes"],
          notChecked: [],
        },
        selection: new Selection([]),
        revealSecret: mock(),
      });

      expect(getByRole("region", { name: "Hidden slides" }).textContent).toMatch(/Margin 42\s*Slide 3\s*“Prices”\s*$/);
      expect(getByRole("region", { name: "Hidden objects on slides" }).textContent).toMatch(
        /An object without readable text\s+Slide 3\s+“Prices”\s+Photo 5/,
      );
      expect(getByRole("region", { name: "Objects beside a slide" }).textContent).toMatch(
        /Ask Erika\s*Slide 3\s*Box 2/,
      );
      expect(getByRole("region", { name: "Speaker notes" }).textContent).toMatch(/Never below 800\s*Slide 3/);
    });
  });

  describe("When a log has personal data", () => {
    test("Then it is shown as it is, with all of its places", () => {
      const { getByRole } = render(ReportDetails, {
        report: {
          fileKind: "text",
          pageCount: null,
          findings: [
            {
              kind: "personalData",
              data: "emailAddress",
              text: "erika@muster.example",
              severity: "medium",
              place: { kind: "line", line: 1, column: 5 },
              furtherPlaces: [{ kind: "line", line: 8, column: 5 }],
              count: 2,
            },
          ],
          checked: ["secrets", "personalData"],
          notChecked: ["personalData"],
        },
        selection: new Selection([]),
        revealSecret: mock(),
      });

      expect(getByRole("region", { name: "Email addresses" }).textContent).toMatch(
        /erika@muster\.example\s*Line 1\s*Column 5\s*1 further place\s*Line 8/,
      );
    });
  });

  describe("When a PDF has hidden layers", () => {
    test("Then each says on which page and layer it is, and an image that it has no text", () => {
      const { getByRole } = render(ReportDetails, {
        report: {
          fileKind: "pdf",
          pageCount: 2,
          findings: [
            {
              kind: "hiddenLayer",
              names: ["Internal", "Prices"],
              text: "Lowest price: 700",
              severity: "high",
              place: coveredText("", "image", 1).place,
            },
            {
              kind: "hiddenLayer",
              names: [],
              text: null,
              severity: "medium",
              place: coveredText("", "image", 2).place,
            },
          ],
          checked: ["hiddenLayers"],
          notChecked: ["hiddenLayers"],
        },
        selection: new Selection([]),
        revealSecret: mock(),
      });

      const text = getByRole("region", { name: "Hidden layers" }).textContent;
      expect(text).toMatch(/Lowest price: 700\s*Layer: Internal, Prices\s*Page 1/);
      expect(text).toMatch(/An image without readable text\s*Page 2/);
    });
  });

  describe("When a PDF has a photo and a file inside", () => {
    test("Then each finding in them says in which file it is, and on which page", () => {
      const holder = coveredText("", "image", 3).place;
      const { getByRole, queryByRole } = render(ReportDetails, {
        report: {
          fileKind: "pdf",
          pageCount: 3,
          findings: [
            {
              kind: "location",
              latitude: 54.5,
              longitude: 7.25,
              severity: "high",
              place: { kind: "inside", file: null, holder, place: { kind: "document" } },
            },
            {
              kind: "hiddenSheet",
              text: "Margin 42",
              isVeryHidden: false,
              severity: "high",
              place: {
                kind: "inside",
                file: "prices.xlsx",
                holder: { kind: "document" },
                place: { kind: "sheet", name: "Margin", cells: null },
              },
            },
          ],
          checked: ["embeddedFiles"],
          notChecked: [],
        },
        selection: new Selection([]),
        revealSecret: mock(),
      });

      expect(getByRole("region", { name: "Place where it was taken" }).textContent).toMatch(
        /insert it again\.\s*54\.50000, 7\.25000\s*Coordinates\s*In a photo, Page 3/,
      );
      expect(getByRole("region", { name: "Hidden sheets" }).textContent).toMatch(
        /Margin 42\s*Sheet “Margin”\s*In prices\.xlsx\s*$/,
      );
      expect(queryByRole("button", { name: /Page 3/ })).toBeNull();
    });
  });

  describe("When a photo tells where it was taken", () => {
    test("Then the coordinates are in the form that maps understand", () => {
      const { getByRole } = render(ReportDetails, {
        report: {
          fileKind: "image",
          pageCount: null,
          findings: [
            { kind: "location", latitude: 54.5, longitude: -7.1234567, severity: "high", place: { kind: "document" } },
          ],
          checked: ["location"],
          notChecked: [],
        },
        selection: new Selection([]),
        revealSecret: mock(),
      });

      expect(getByRole("region", { name: "Place where it was taken" }).textContent).toMatch(
        /54\.50000, -7\.12346\s*Coordinates/,
      );
    });
  });

  describe("When a log has a password at three places", () => {
    /**
     * Shows the report of a log.
     *
     * @param revealSecret - Gets the password.
     * @returns What was drawn.
     */
    function renderLog(revealSecret: RevealSecret): RenderResult<typeof ReportDetails> {
      return render(ReportDetails, {
        report: {
          fileKind: "text",
          pageCount: null,
          findings: [secret("password", 4, [12, 40])],
          checked: ["secrets"],
          notChecked: ["personalData"],
        },
        selection: new Selection([]),
        revealSecret,
      });
    }

    test("Then it is masked, with its name, its first place and the others behind it", () => {
      const { getByRole } = renderLog(mock());

      const row = getByRole("region", { name: "Passwords" }).querySelector("li");
      expect(row?.querySelector("q")?.textContent).toBe("••••••••");
      expect(row?.textContent).toMatch(/password.*Line 12\s+Column 5/s);
      expect(row?.querySelector("details")?.textContent).toMatch(/2 further places\s+Line 40\s+Column 5\s+and 1 more/);
    });

    test("Then a button shows it, and hides it again", async () => {
      const revealSecret = mock(() => Promise.resolve("hunter2"));
      const { getByRole, findByText, queryByText } = renderLog(revealSecret);

      await fireEvent.click(getByRole("button", { name: "Show secret" }));
      expect(await findByText("hunter2")).toBeTruthy();
      expect(revealSecret).toHaveBeenCalledWith(4);

      await fireEvent.click(getByRole("button", { name: "Hide secret" }));
      expect(queryByText("hunter2")).toBeNull();
    });
  });

  describe("When a recorded web request has a cookie", () => {
    test("Then its place is the request with its address and part", () => {
      const cookie = secret("sid", 0, []);
      const { getByRole } = render(ReportDetails, {
        report: {
          fileKind: "webRequests",
          pageCount: null,
          findings: [
            {
              ...cookie,
              secret: "cookie",
              count: 1,
              place: { kind: "request", number: 3, method: "GET", address: "shop.example/", part: "requestHeaders" },
            },
          ],
          checked: ["secrets"],
          notChecked: [],
        },
        selection: new Selection([]),
        revealSecret: mock(),
      });

      const row = getByRole("region", { name: "Cookies" }).querySelector("li");
      expect(row?.textContent).toMatch(/Request 3, sent headers\s+GET shop\.example\//);
      expect(row?.querySelector("details")).toBeNull();
    });
  });
});
