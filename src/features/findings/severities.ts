import type { Component } from "svelte";
import OctagonAlert from "@lucide/svelte/icons/octagon-alert";
import TriangleAlert from "@lucide/svelte/icons/triangle-alert";
import type { Severity } from "../../backend/generated/Severity";

/** How a severity looks. */
export interface SeverityLook {
  /** Its icon. */
  readonly icon: Component;
  /** Its colour. */
  readonly tone: "danger" | "warning";
}

/** How each severity looks. */
export const SEVERITIES: Readonly<Record<Severity, SeverityLook>> = {
  high: { icon: OctagonAlert, tone: "danger" },
  medium: { icon: TriangleAlert, tone: "warning" },
};
