/* @refresh reload */
import { Form, createForm } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import { TagMutation, TagQueryOption } from "@thc/query"
import type { JSX } from "solid-js"
import { Show } from "solid-js"

import { FormActionBar } from "~/component/form"
import { PageLayout } from "~/layout/PageLayout"
import { palette } from "~/style/color/palette.stylex"
import { px } from "~/style/tokens.stylex"
import * as typography from "~/style/typography"
import {
	createEntityFormSubmit,
	PendingCorrectionBoundary,
} from "~/view/correction/pendingCorrection"

import { TagFormAltNamesField } from "./comp/TagAltNames"
import { TagFormDescriptionField } from "./comp/TagDescription"
import { TagFormDesc } from "./comp/TagFormActions"
import { TagFormNameField } from "./comp/TagName"
import { TagFormRelationsField } from "./comp/TagRelationsField"
import { TagFormShortDescriptionField } from "./comp/TagShortDescription"
import { TagFormTypeField } from "./comp/TagTypeField"
import { TagFormProvider } from "./context"
import { toTagFormInitValue } from "./hook/init"
import type { TagFormProps as Props } from "./hook/init"
import { TagFormSchema } from "./schema"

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
	formField6: {
		gridColumnStart: "1",
		gridColumnEnd: { default: "-1", "@media (min-width: 64rem)": "6" },
	},
	formField4: {
		gridColumnStart: "1",
		gridColumnEnd: { default: "-1", "@media (min-width: 64rem)": "4" },
	},
	fullField: {
		gridColumn: "1 / -1",
	},
})

export function EditTagPage(props: Props): JSX.Element {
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
						fallback={t`Edit Tag`}
					>
						Create Tag
					</Show>
				</h1>
			</div>
		</div>
	)
}

function FormContent(props: Props) {
	const initialValues = toTagFormInitValue(props)

	const form = createForm({
		schema: TagFormSchema,
		initialInput: initialValues,
	})

	const { handleSubmit, isSubmitting, mutation, pendingCorrectionId } =
		createEntityFormSubmit({
			form,
			entityType: "Tag",
			target: props,
			mutation: TagMutation.getInstance(),
			onCreateSuccess(client) {
				void client.invalidateQueries({
					queryKey: [TagQueryOption.QUERY_KEYS.DETAIL_KEYWORD],
				})
			},
		})

	return (
		<PendingCorrectionBoundary correctionId={pendingCorrectionId()}>
			<TagFormProvider
				value={{
					get tag() {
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
						<TagFormNameField styles={styles.formField6} />
						<TagFormTypeField styles={styles.formField4} />
						<TagFormShortDescriptionField styles={styles.formField6} />
						<TagFormDescriptionField styles={styles.formField6} />
						<TagFormAltNamesField styles={styles.formField6} />
						<TagFormRelationsField styles={styles.formField6} />
						<TagFormDesc
							styles={styles.fullField}
							mutation={mutation}
						/>
					</div>
					<FormActionBar
						submitting={isSubmitting()}
						disabled={isSubmitting()}
					/>
				</Form>
			</TagFormProvider>
		</PendingCorrectionBoundary>
	)
}
