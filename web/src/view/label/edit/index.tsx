/* @refresh reload */
import { createForm, getInput } from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { JSX } from "solid-js"
import { Show, untrack } from "solid-js"

import { ExternalLinksField } from "~/component/form/ExternalLinksField"
import { useArrayField } from "~/component/form/useArrayField"
import {
	createLabelMutation,
	upsertLabelCorrectionMutation,
	updateLabelPendingCorrectionMutation,
} from "~/hey-api/@tanstack/solid-query.gen"
import { PageLayout } from "~/layout/PageLayout"
import { palette } from "~/style/color/palette.stylex"
import { px } from "~/style/tokens.stylex"
import * as typography from "~/style/typography"
import type { EntityFormProps } from "~/view/correction/model"
import { CorrectionFormActions } from "~/view/correction/submission/CorrectionFormActions"
import { createEntityFormSubmit } from "~/view/correction/submission/form"
import { SearchTermsField } from "~/view/entity/SearchTermsField"

import { LabelDateFields } from "./comp/LabelDateFields"
import { LabelFormDesc } from "./comp/LabelFormDesc"
import { LabelFoundersField } from "./comp/LabelFoundersField"
import { LabelLocalizedNamesField } from "./comp/LabelLocalizedNamesField"
import { LabelNameField } from "./comp/LabelNameField"
import { LabelFormProvider } from "./context"
import { LabelFormSchema } from "./schema"
import type { LabelFormInput } from "./schema"

const styles = stylex.create({
	page: { display: "grid", gridTemplateRows: "auto 1fr auto" },
	header: {
		borderBottomWidth: "1px",
		borderBottomStyle: "solid",
		borderColor: palette.slate[300],
		padding: px[32],
	},
	headerContent: { display: "flex", alignItems: "center", gap: px[16] },
	form: {
		display: "grid",
		gridTemplateColumns: {
			default: "repeat(1, minmax(0, 1fr))",
			"@media (min-width: 64rem)": "repeat(12, minmax(0, 1fr))",
		},
		columnGap: px[8],
		rowGap: px[32],
		padding: px[32],
		paddingBottom: "0rem",
	},
	fieldPlacement: {
		gridColumnStart: "1",
		gridColumnEnd: { default: "-1", "@media (min-width: 64rem)": "7" },
	},
})

type Props = EntityFormProps<LabelFormInput["data"]>

function PageHeader(props: { type: Props["type"] }) {
	const { t } = useLingui()
	return (
		<div {...stylex.attrs(styles.header)}>
			<div {...stylex.attrs(styles.headerContent)}>
				<h1 {...stylex.attrs(typography.heading.md)}>
					<Show
						when={props.type === "new"}
						fallback={t`Edit Label`}
					>
						Create Label
					</Show>
				</h1>
			</div>
		</div>
	)
}

export function EditLabelPage(props: Props): JSX.Element {
	const form = createForm({
		schema: LabelFormSchema,
		initialInput: untrack(() =>
			props.type === "edit" ? props.initialInput : undefined,
		) ?? {
			data: { localized_names: [], founders: [], links: [] },
		},
	})

	const searchTerms = useArrayField(form, { path: ["data", "search_terms"] })
	const links = useArrayField(form, { path: ["data", "links"] })

	const { CorrectionForm, formProps, EditField, actionProps, submissionError } =
		createEntityFormSubmit({
			form,
			entityType: "Label",
			target: props,
			references() {
				const { founders, localized_names } = getInput(form).data
				return {
					artists: founders,
					languages: localized_names?.map(({ language }) => language) ?? [],
				}
			},
			mutations: {
				create: createLabelMutation,
				submit: upsertLabelCorrectionMutation,
				update: updateLabelPendingCorrectionMutation,
			},
		})

	return (
		<PageLayout styles={styles.page}>
			<PageHeader type={props.type} />
			<LabelFormProvider value={{ formStore: form }}>
				<CorrectionForm
					of={form}
					{...formProps}
				>
					<div {...stylex.attrs(styles.form)}>
						<EditField
							field="name"
							styles={styles.fieldPlacement}
						>
							<LabelNameField styles={styles.fieldPlacement} />
						</EditField>
						<EditField
							field="dates"
							styles={styles.fieldPlacement}
						>
							<LabelDateFields styles={styles.fieldPlacement} />
						</EditField>
						<EditField
							field="localized_names"
							styles={styles.fieldPlacement}
						>
							<LabelLocalizedNamesField styles={styles.fieldPlacement} />
						</EditField>
						<EditField
							field="search_terms"
							styles={styles.fieldPlacement}
						>
							<SearchTermsField
								field={searchTerms}
								styles={styles.fieldPlacement}
							/>
						</EditField>
						<EditField
							field="founders"
							styles={styles.fieldPlacement}
						>
							<LabelFoundersField styles={styles.fieldPlacement} />
						</EditField>
						<EditField
							field="links"
							styles={styles.fieldPlacement}
						>
							<ExternalLinksField
								field={links}
								styles={styles.fieldPlacement}
							/>
						</EditField>
						<LabelFormDesc
							styles={styles.fieldPlacement}
							error={submissionError()}
						/>
					</div>
					<CorrectionFormActions {...actionProps} />
				</CorrectionForm>
			</LabelFormProvider>
		</PageLayout>
	)
}
