/* @refresh reload */
import { createForm, getInput } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { JSX } from "solid-js"
import { Show, untrack } from "solid-js"

import { AlternativeNamesField } from "~/component/form/AlternativeNamesField"
import { useArrayField } from "~/component/form/useArrayField"
import {
	createTagMutation,
	upsertTagCorrectionMutation,
	updateTagPendingCorrectionMutation,
} from "~/hey-api/@tanstack/solid-query.gen"
import { PageLayout } from "~/layout/PageLayout"
import { palette } from "~/style/color/palette.stylex"
import { px } from "~/style/tokens.stylex"
import * as typography from "~/style/typography"
import type { EntityFormProps } from "~/view/correction/model"
import { CorrectionFormActions } from "~/view/correction/submission/CorrectionFormActions"
import { createEntityFormSubmit } from "~/view/correction/submission/form"

import { TagFormDescriptionField } from "./comp/TagDescription"
import { TagFormDesc } from "./comp/TagFormActions"
import { TagFormNameField } from "./comp/TagName"
import { TagFormRelationsField } from "./comp/TagRelationsField"
import { TagFormShortDescriptionField } from "./comp/TagShortDescription"
import { TagFormTypeField } from "./comp/TagTypeField"
import { TagFormProvider } from "./context"
import { TagFormSchema } from "./schema"
import type { TagFormInput } from "./schema"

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

type Props = EntityFormProps<TagFormInput["data"]>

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
	const form = createForm({
		schema: TagFormSchema,
		initialInput: untrack(() =>
			props.type === "edit" ? props.initialInput : undefined,
		) ?? { data: { alternative_names: [], relations: [] } },
	})

	const alternativeNames = useArrayField(form, {
		path: ["data", "alternative_names"],
	})

	const { CorrectionForm, formProps, EditField, actionProps, submissionError } =
		createEntityFormSubmit({
			form,
			entityType: "Tag",
			target: props,
			references() {
				const { relations } = getInput(form).data
				return { tags: relations?.map(({ tag }) => tag) ?? [] }
			},
			mutations: {
				create: createTagMutation,
				submit: upsertTagCorrectionMutation,
				update: updateTagPendingCorrectionMutation,
			},
		})

	return (
		<TagFormProvider
			value={{
				get tagId() {
					return props.type === "edit" ? props.entityId : undefined
				},
				formStore: form,
			}}
		>
			<CorrectionForm
				of={form}
				{...formProps}
			>
				<div {...stylex.attrs(styles.form)}>
					<EditField
						field="name"
						styles={styles.formField6}
					>
						<TagFormNameField styles={styles.formField6} />
					</EditField>
					<EditField
						field="type"
						styles={styles.formField4}
					>
						<TagFormTypeField styles={styles.formField4} />
					</EditField>
					<EditField
						field="short_description"
						styles={styles.formField6}
					>
						<TagFormShortDescriptionField styles={styles.formField6} />
					</EditField>
					<EditField
						field="description"
						styles={styles.formField6}
					>
						<TagFormDescriptionField styles={styles.formField6} />
					</EditField>
					<EditField
						field="alternative_names"
						styles={styles.formField6}
					>
						<AlternativeNamesField
							field={alternativeNames}
							styles={styles.formField6}
						/>
					</EditField>
					<EditField
						field="relations"
						styles={styles.formField6}
					>
						<TagFormRelationsField styles={styles.formField6} />
					</EditField>
					<TagFormDesc
						styles={styles.fullField}
						error={submissionError()}
					/>
				</div>
				<CorrectionFormActions {...actionProps} />
			</CorrectionForm>
		</TagFormProvider>
	)
}
