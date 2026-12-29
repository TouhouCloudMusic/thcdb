import { createForm, getInput } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { JSX } from "solid-js"
import { createEffect, Show, untrack } from "solid-js"

import { AlternativeNamesField } from "~/component/form/AlternativeNamesField"
import { ExternalLinksField } from "~/component/form/ExternalLinksField"
import { useArrayField } from "~/component/form/useArrayField"
import { NewEventCorrection } from "~/domain/event"
import {
	createEventMutation,
	upsertEventCorrectionMutation,
	updateEventPendingCorrectionMutation,
} from "~/hey-api/@tanstack/solid-query.gen"
import { PageLayout } from "~/layout/PageLayout"
import { palette } from "~/style/color/palette.stylex"
import { px } from "~/style/tokens.stylex"
import * as typography from "~/style/typography"
import type { EntityFormProps } from "~/view/correction/model"
import { CorrectionFormActions } from "~/view/correction/submission/CorrectionFormActions"
import { createEntityFormSubmit } from "~/view/correction/submission/form"

import { EventDateFields } from "./comp/EventDateFields"
import { EventDescriptionField } from "./comp/EventDescriptionField"
import { EventFormDesc } from "./comp/EventFormDesc"
import { EventLocationField } from "./comp/EventLocationField"
import { EventNameField } from "./comp/EventNameField"
import { EventShortDescriptionField } from "./comp/EventShortDescriptionField"
import { EventFormProvider } from "./context"

const styles = stylex.create({
	page: { display: "grid", gridTemplateRows: "auto 1fr auto" },
	pageHeader: {
		borderBottomWidth: "1px",
		borderBottomStyle: "solid",
		borderColor: palette.slate[300],
		padding: px[32],
	},
	headingRow: { display: "flex", alignItems: "center", gap: px[16] },
	form: {
		display: "grid",
		gridTemplateColumns: {
			default: "repeat(1, minmax(0, 1fr))",
			"@media (min-width: 64rem)": "repeat(12, minmax(0, 1fr))",
		},
		columnGap: px[8],
		rowGap: px[32],
		paddingTop: px[32],
		paddingInline: px[32],
		paddingBottom: 0,
	},
	formField7: {
		gridColumnStart: "1",
		gridColumnEnd: { default: "-1", "@media (min-width: 64rem)": "7" },
	},
})

type Props = EntityFormProps<NewEventCorrection["data"]>

export function EditEventPage(props: Props): JSX.Element {
	return (
		<PageLayout styles={styles.page}>
			<PageHeader type={props.type} />
			<FormContent {...props} />
		</PageLayout>
	)
}

function PageHeader(props: { type: Props["type"] }) {
	const { t } = useLingui()
	return (
		<div {...stylex.attrs(styles.pageHeader)}>
			<div {...stylex.attrs(styles.headingRow)}>
				<h1 {...stylex.attrs(typography.heading.md)}>
					<Show
						when={props.type === "new"}
						fallback={t`Edit Event`}
					>
						Create Event
					</Show>
				</h1>
			</div>
		</div>
	)
}

function FormContent(props: Props) {
	const form = createForm({
		schema: NewEventCorrection,
		initialInput: untrack(() =>
			props.type === "edit" ? props.initialInput : undefined,
		) ?? { data: { alternative_names: [], links: [] } },
	})

	const alternativeNames = useArrayField(form, {
		path: ["data", "alternative_names"],
	})
	const links = useArrayField(form, { path: ["data", "links"] })

	if (import.meta.env.DEV) {
		createEffect(() => {
			const val = getInput(form)
			console.log(val)
		})
	}

	const { CorrectionForm, formProps, EditField, actionProps, submissionError } =
		createEntityFormSubmit({
			form,
			entityType: "Event",
			target: props,
			references() {
				return {}
			},
			mutations: {
				create: createEventMutation,
				submit: upsertEventCorrectionMutation,
				update: updateEventPendingCorrectionMutation,
			},
		})

	return (
		<EventFormProvider value={{ formStore: form }}>
			<CorrectionForm
				of={form}
				{...formProps}
			>
				<div {...stylex.attrs(styles.form)}>
					<EditField
						field="name"
						styles={styles.formField7}
					>
						<EventNameField styles={styles.formField7} />
					</EditField>
					<EditField
						field="short_description"
						styles={styles.formField7}
					>
						<EventShortDescriptionField styles={styles.formField7} />
					</EditField>
					<EditField
						field="dates"
						styles={styles.formField7}
					>
						<EventDateFields styles={styles.formField7} />
					</EditField>
					<EditField
						field="location"
						styles={styles.formField7}
					>
						<EventLocationField styles={styles.formField7} />
					</EditField>
					<EditField
						field="description"
						styles={styles.formField7}
					>
						<EventDescriptionField styles={styles.formField7} />
					</EditField>
					<EditField
						field="alternative_names"
						styles={styles.formField7}
					>
						<AlternativeNamesField
							field={alternativeNames}
							styles={styles.formField7}
						/>
					</EditField>
					<EditField
						field="links"
						styles={styles.formField7}
					>
						<ExternalLinksField
							field={links}
							styles={styles.formField7}
						/>
					</EditField>
					<EventFormDesc
						styles={styles.formField7}
						error={submissionError()}
					/>
				</div>
				<CorrectionFormActions {...actionProps} />
			</CorrectionForm>
		</EventFormProvider>
	)
}
