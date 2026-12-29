import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import { Link } from "@tanstack/solid-router"
import { onMount, Show } from "solid-js"

import { FormComp } from "~/component/atomic/form"
import { link } from "~/style/link"
import { px } from "~/style/tokens.stylex"

import type { SubmissionError } from "./mutation"

const styles = stylex.create({
	submissionError: {
		display: "flex",
		flexDirection: "column",
		alignItems: "flex-start",
		gap: px[8],
		gridColumn: "1 / -1",
		overflowWrap: "anywhere",
	},
})

type SubmissionErrorProps = {
	error: SubmissionError | undefined
	styles?: StyleXStyles
}

export function CorrectionSubmissionError(props: SubmissionErrorProps) {
	const { t } = useLingui()
	const message = (error: SubmissionError) => {
		switch (error.kind) {
			case "SubmissionChanged": {
				return t`This correction has a newer submission. Your edits are still here.`
			}
			case "EmptyProposal": {
				return t`Change at least one field before submitting a correction.`
			}
			case "DuplicateSubmission": {
				return t`This revision matches the current correction. Change a field or the description.`
			}
			case "PreviewFailed": {
				return error.message ?? t`Request failed.`
			}
			case "InvalidInput": {
				return error.message
			}
		}
	}

	return (
		<Show
			when={props.error}
			keyed
		>
			{(error) => (
				<div
					role="alert"
					ref={(element) => {
						onMount(() => element.scrollIntoView({ block: "center" }))
					}}
					{...stylex.attrs(styles.submissionError)}
				>
					<FormComp.ErrorMessage styles={props.styles}>
						{message(error)}
					</FormComp.ErrorMessage>
					{error.kind === "SubmissionChanged" && (
						<Link
							to="/correction/$id"
							params={{ id: String(error.correction_id) }}
							target="_blank"
							class={stylex.attrs(link.base, link.withUnderline).class}
						>
							{t`Open the latest correction`}
						</Link>
					)}
				</div>
			)}
		</Show>
	)
}
