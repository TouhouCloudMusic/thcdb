import { Field } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import type { StyleXStyles } from "@stylexjs/stylex"
import * as stylex from "@stylexjs/stylex"
import { For } from "solid-js"

import { FormComp } from "~/component/atomic/form"
import { DateWithPrecision as DateWithPrecisionInput } from "~/component/form/DateWithPrecision"
import { formStyles } from "~/style/primitives"
import { px } from "~/style/tokens.stylex"

import { useEventForm } from "../context"

const styles = stylex.create({
	dateField: {
		display: "grid",
		minWidth: 0,
		gridTemplateColumns: "subgrid",
		rowGap: px[8],
	},
	fieldLabel: { gridColumn: "1 / -1", margin: 0 },
})

type Props = {
	styles?: StyleXStyles
}

type DateFieldKey = "start" | "end"

type DateFieldDescriptor = {
	key: DateFieldKey
	label: string
}

export function EventDateFields(props: Props) {
	const { t } = useLingui()
	const { formStore } = useEventForm()

	const fields: DateFieldDescriptor[] = [
		{
			key: "start",
			get label() {
				return t`Start date`
			},
		},
		{
			key: "end",
			get label() {
				return t`End date`
			},
		},
	]

	return (
		<For each={fields}>
			{(descriptor) => (
				<Field
					of={formStore}
					path={["data", "dates", descriptor.key]}
				>
					{(field) => (
						<fieldset
							{...stylex.attrs(styles.dateField, props.styles)}
							aria-label={descriptor.label}
						>
							<span {...stylex.attrs(formStyles.label, styles.fieldLabel)}>
								{descriptor.label}
							</span>
							<DateWithPrecisionInput
								invalid={field.errors !== null}
								value={field.input}
								setValue={field.onInput}
							/>
							<For each={field.errors}>
								{(error) => (
									<FormComp.ErrorMessage
										role="alert"
										styles={styles.fieldLabel}
									>
										{error}
									</FormComp.ErrorMessage>
								)}
							</For>
						</fieldset>
					)}
				</Field>
			)}
		</For>
	)
}
