import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import { createEffect, on, onCleanup, Show } from "solid-js"

import { Button } from "~/component/atomic/button"
import { Dialog } from "~/component/dialog"
import { FormActionBar } from "~/component/form"
import { useInvalidReferenceCount } from "~/component/form/reference"
import { palette } from "~/style/color/palette.stylex"
import { fontSizes, px, radius } from "~/style/tokens.stylex"

import { DiffEntries } from "../DiffEntries"
import type { createEntityFormSubmit } from "./form"

const styles = stylex.create({
	summary: {
		display: "flex",
		flexWrap: "wrap",
		alignItems: "center",
		color: palette.reimu[700],
		marginInlineEnd: "auto",
		fontSize: fontSizes.sm,
		gap: px[4],
	},
	content: {
		display: "grid",
		gridTemplateRows: "auto minmax(0, 1fr) auto",
		width: "min(60rem, 100% - 2rem)",
		maxHeight: "calc(100dvh - 2rem)",
		borderRadius: radius.md,
		boxShadow: "var(--shadow-2)",
	},
	title: {
		padding: px[16],
		fontSize: fontSizes.lg,
	},
	body: { overflow: "auto" },
	description: {
		paddingInline: px[16],
		whiteSpace: "pre-wrap",
		overflowWrap: "anywhere",
	},
	actions: {
		display: "flex",
		flexWrap: "wrap",
		gap: px[8],
		justifyContent: "end",
		padding: px[16],
	},
})

function locateInvalidReference(form: HTMLFormElement | null | undefined) {
	if (!form) return
	if (!form.querySelector("[data-invalid-reference]")) {
		form
			.querySelector<HTMLButtonElement>("[data-reveal-invalid-reference]")
			?.click()
	}
	const label = form.querySelector<HTMLElement>("[data-invalid-reference]")
	label?.focus({ preventScroll: true })
	label?.scrollIntoView({ block: "center" })
}

type Props = ReturnType<typeof createEntityFormSubmit>["actionProps"] & {
	styles?: StyleXStyles
	onSubmit?: () => void
}

export function CorrectionFormActions(props: Props) {
	const { t } = useLingui()
	const invalidCount = useInvalidReferenceCount()
	let submitButton: HTMLButtonElement | undefined
	const editAll = () => {
		props.preview?.editAll()
		submitButton?.form
			?.querySelector<HTMLElement>("input, textarea, button")
			?.focus()
	}
	createEffect(
		on(
			() => props.submitting,
			(submitting) => {
				const form = submitButton?.form
				if (submitting || !props.focusErrors || !form) return
				const frame = requestAnimationFrame(() => {
					if (invalidCount() > 0) locateInvalidReference(form)
					else {
						const target = form.querySelector<HTMLElement>(
							'[aria-invalid="true"], [data-form-error], [data-reveal-error]',
						)
						if (target?.hasAttribute("data-reveal-error")) target.click()
						else target?.focus()
					}
				})
				onCleanup(() => cancelAnimationFrame(frame))
			},
		),
	)
	return (
		<>
			<FormActionBar
				styles={props.styles}
				submitRef={(element) => {
					submitButton = element
				}}
				submitting={props.submitting}
				disabled={
					props.submitting
					|| invalidCount() > 0
					|| props.preview?.hasUnresolved()
				}
				onSubmit={props.onSubmit}
				submitLabel={
					props.preview && !props.preview.isUpdating() ? t`Preview` : undefined
				}
			>
				<Show when={invalidCount() > 0}>
					<output {...stylex.attrs(styles.summary)}>
						{t`Replace or remove invalid references (${invalidCount()}).`}
						<Button
							type="button"
							appearance="ghost"
							tone="reimu"
							size="sm"
							onClick={() => locateInvalidReference(submitButton?.form)}
						>{t`Go to first`}</Button>
					</output>
				</Show>
				<Show when={props.preview?.resolving()}>
					<Button
						type="button"
						appearance="outline"
						tone="gray"
						size="sm"
						disabled={props.submitting || props.preview?.hasUnresolved()}
						onClick={editAll}
					>{t`Edit all fields`}</Button>
				</Show>
			</FormActionBar>
			<Show
				when={props.preview?.confirmation()}
				keyed
			>
				{(preview) => (
					<Dialog.Root
						open
						onOpenChange={preview.cancel}
					>
						<Dialog.Portal>
							<Dialog.Overlay />
							<Dialog.Content
								styles={styles.content}
								onCloseAutoFocus={() => submitButton?.focus()}
							>
								<Dialog.Title
									styles={styles.title}
								>{t`Changes to the latest published version`}</Dialog.Title>
								<div {...stylex.attrs(styles.body)}>
									<DiffEntries
										entityType={preview.entityType}
										changes={preview.changes}
									/>
									<Show when={preview.description}>
										<Dialog.Description styles={styles.description}>
											{preview.description}
										</Dialog.Description>
									</Show>
								</div>
								<div {...stylex.attrs(styles.actions)}>
									<Dialog.CloseButton
										aria-label={t`Continue editing`}
										appearance="ghost"
										tone="gray"
										size="sm"
									>{t`Continue editing`}</Dialog.CloseButton>
									<Show when={preview.changes.length > 0}>
										<Button
											appearance="solid"
											tone="gray"
											size="sm"
											disabled={invalidCount() > 0}
											onClick={preview.confirm}
										>{t`Confirm and submit`}</Button>
									</Show>
								</div>
							</Dialog.Content>
						</Dialog.Portal>
					</Dialog.Root>
				)}
			</Show>
		</>
	)
}
