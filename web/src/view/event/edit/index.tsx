import { Form, createForm, getInput } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { EventMutation, EventQueryOption } from "@thc/query"
import type { JSX } from "solid-js"
import { createEffect, Show } from "solid-js"

import { FormActionBar } from "~/component/form"
import { ExternalLinksField } from "~/component/form/ExternalLinksField"
import { useArrayField } from "~/component/form/useArrayField"
import { NewEventCorrection } from "~/domain/event"
import { PageLayout } from "~/layout/PageLayout"
import { palette } from "~/style/color/palette.stylex"
import { px } from "~/style/tokens.stylex"
import * as typography from "~/style/typography"
import {
	createEntityFormSubmit,
	PendingCorrectionBoundary,
} from "~/view/correction/pendingCorrection"

import { EventAlternativeNamesField } from "./comp/EventAlternativeNamesField"
import { EventDateFields } from "./comp/EventDateFields"
import { EventDescriptionField } from "./comp/EventDescriptionField"
import { EventFormDesc } from "./comp/EventFormDesc"
import { EventLocationField } from "./comp/EventLocationField"
import { EventNameField } from "./comp/EventNameField"
import { EventShortDescriptionField } from "./comp/EventShortDescriptionField"
import { EventFormProvider } from "./context"
import { toEventFormInitValue } from "./hook/init"
import type { EventFormProps as Props } from "./hook/init"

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
	const initialValues = toEventFormInitValue(props)

	const form = createForm({
		schema: NewEventCorrection,
		initialInput: initialValues,
	})

	const links = useArrayField(form, { path: ["data", "links"] })

	if (import.meta.env.DEV) {
		createEffect(() => {
			const val = getInput(form)
			console.log(val)
		})
	}

	const { handleSubmit, isSubmitting, mutation, pendingCorrectionId } =
		createEntityFormSubmit({
			form,
			entityType: "Event",
			target: props,
			mutation: EventMutation.getInstance(),
			onCreateSuccess(client) {
				void client.invalidateQueries({
					queryKey: [EventQueryOption.QUERY_KEYS.DETAIL_KEYWORD],
				})
			},
		})

	return (
		<PendingCorrectionBoundary correctionId={pendingCorrectionId()}>
			<EventFormProvider
				value={{
					get event() {
						if (props.type === "edit") {
							return props.entity
						}
					},
					formStore: form,
				}}
			>
				<Form
					of={form}
					onSubmit={handleSubmit}
				>
					<div {...stylex.attrs(styles.form)}>
						<EventNameField styles={styles.formField7} />
						<EventShortDescriptionField styles={styles.formField7} />
						<EventDateFields styles={styles.formField7} />
						<EventLocationField styles={styles.formField7} />
						<EventDescriptionField styles={styles.formField7} />
						<EventAlternativeNamesField styles={styles.formField7} />
						<ExternalLinksField
							field={links}
							styles={styles.formField7}
						/>
						<EventFormDesc
							styles={styles.formField7}
							mutation={mutation}
						/>
					</div>
					<FormActionBar
						submitting={isSubmitting()}
						disabled={isSubmitting()}
					/>
				</Form>
			</EventFormProvider>
		</PendingCorrectionBoundary>
	)
}
