import { Field } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { StyleXStyles } from "@stylexjs/stylex"
import { For } from "solid-js"

import { InputField } from "~/component/atomic/form/Input"
import { lineHeights, fontSizes, px } from "~/style/tokens.stylex"
import { CorrectionSubmissionError } from "~/view/correction/submission/CorrectionSubmissionError"
import type { SubmissionError } from "~/view/correction/submission/mutation"

import { useLabelForm } from "../context"

const styles = stylex.create({
	field: {
		display: "flex",
		flexDirection: "column",
		gap: px[16],
	},
	description: { minHeight: px[128] },
	errors: { display: "flex", flexDirection: "column" },
	errorMessage: { fontSize: fontSizes.lg, lineHeight: lineHeights.lg },
})

type Props = {
	error: SubmissionError | undefined
	styles?: StyleXStyles
}

export function LabelFormDesc(props: Props) {
	const { t } = useLingui()
	const { formStore } = useLabelForm()

	return (
		<div {...stylex.attrs(styles.field, props.styles)}>
			<Field
				of={formStore}
				path={["description"]}
			>
				{(field) => (
					<InputField.Root>
						<InputField.Label>{t`Correction Description`}</InputField.Label>
						<InputField.Textarea
							{...field.props}
							value={field.input ?? ""}
							styles={styles.description}
						/>
						<For each={field.errors}>
							{(error) => <InputField.Error>{error}</InputField.Error>}
						</For>
					</InputField.Root>
				)}
			</Field>

			<div {...stylex.attrs(styles.errors)}>
				<CorrectionSubmissionError
					error={props.error}
					styles={styles.errorMessage}
				/>
			</div>
		</div>
	)
}
