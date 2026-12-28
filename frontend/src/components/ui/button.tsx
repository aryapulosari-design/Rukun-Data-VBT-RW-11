import { Slot } from "@radix-ui/react-slot";
import { cva, type VariantProps } from "class-variance-authority";
import type { ComponentProps } from "react";
import { twMerge } from "tailwind-merge";
// shadcn/ui Button, disesuaikan dengan sasaran sentuh RukunData.
const variants = cva(
  "inline-flex items-center justify-center gap-2 min-h-11 rounded-xl font-semibold transition-colors duration-150 disabled:opacity-60 disabled:cursor-wait",
  {
    variants: {
      variant: {
        default: "bg-primary text-white hover:bg-hover px-5",
        outline:
          "border border-line bg-white text-primary hover:bg-canvas px-4",
        link: "text-primary underline underline-offset-4 hover:text-hover",
        destructive: "bg-red-800 text-white px-4",
      },
    },
    defaultVariants: { variant: "default" },
  },
);
export function Button({
  asChild,
  variant,
  className,
  type = "button",
  ...props
}: ComponentProps<"button"> &
  VariantProps<typeof variants> & { asChild?: boolean }) {
  const Component = asChild ? Slot : "button";
  return (
    <Component
      type={asChild ? undefined : type}
      data-slot="button"
      className={twMerge(variants({ variant }), className)}
      {...props}
    />
  );
}
