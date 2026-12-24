import { Field } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import type { StyleXStyles } from "@stylexjs/stylex"
import * as stylex from "@stylexjs/stylex"
import { For } from "solid-js"

import { InputField } from "~/component/atomic/form/Input"
import { lineHeights, fontSizes, px } from "~/style/tokens.stylex"
import { CorrectionSubmissionError } from "~/view/correction/submission/CorrectionSubmissionError"
import type { SubmissionError } from "~/view/correction/submission/mutation"

import { useEventForm } from "../context"

const styles = stylex.create({
	correction: { display: "flex", flexDirection: "column", gap: px[16] },
	descriptionInput: { minHeight: px[128] },
	field: { display: "flex", flexDirection: "column" },
	error: { fontSize: fontSizes.lg, lineHeight: lineHeights.lg },
})

type Props = {
	error: SubmissionError | undefined
	styles?: StyleXStyles
}

export function EventFormDesc(props: Props) {
	const { t } = useLingui()
	const { formStore } = useEventForm()

	return (
		<div {...stylex.attrs(styles.correction, props.styles)}>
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
							styles={styles.descriptionInput}
						/>

						<For each={field.errors}>
							{(error) => <InputField.Error>{error}</InputField.Error>}
						</For>
					</InputField.Root>
				)}
			</Field>

			<div {...stylex.attrs(styles.field)}>
				<CorrectionSubmissionError
					error={props.error}
					styles={styles.error}
				/>
			</div>
		</div>
	)
}
