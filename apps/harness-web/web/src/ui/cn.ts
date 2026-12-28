import { type ClassValue, clsx } from "clsx";
import { extendTailwindMerge } from "tailwind-merge";

const merge = extendTailwindMerge({
  extend: {
    theme: { text: ["body", "detail", "reading", "small"], radius: ["card", "composer"] },
  },
});

export function cn(...classes: ClassValue[]): string {
  return merge(clsx(classes));
}
