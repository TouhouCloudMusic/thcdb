import {
	Field,
	Form,
	createForm,
	getDeepErrors,
	getInput,
} from "@formisch/solid"
import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { JSX } from "solid-js"
import { createEffect, For, untrack } from "solid-js"

import { FormComp } from "~/component/atomic/form"
import { InputField } from "~/component/atomic/form/Input"
import { FormActionBar } from "~/component/form"
import { DateWithPrecision } from "~/component/form/DateWithPrecision"
import { ExternalLinksField } from "~/component/form/ExternalLinksField"
import { useArrayField } from "~/component/form/useArrayField"
import {
	createReleaseMutation,
	updateReleaseMutation,
	updateReleasePendingCorrectionMutation,
} from "~/hey-api/@tanstack/solid-query.gen"
import { FormPageLayout } from "~/layout/FormPageLayout"
import { formLayout } from "~/style/formLayout"
import { formStyles } from "~/style/primitives"
import { px } from "~/style/tokens.stylex"
import type { EntityFormProps } from "~/view/correction/model"
import { CorrectionSubmissionError } from "~/view/correction/submission/CorrectionSubmissionError"
import { createEntityFormSubmit } from "~/view/correction/submission/form"

import { LocalizedTitlesField } from "./comp/LocalizedTitlesField"
import { ReleaseArtistsField } from "./comp/ReleaseArtistsField"
import { ReleaseCatalogNumbersField } from "./comp/ReleaseCatalogNumbersField"
import { ReleaseCreditsField } from "./comp/ReleaseCreditsField"
import { ReleaseEventsField } from "./comp/ReleaseEventsField"
import { ReleaseTracksField } from "./comp/ReleaseTracksField"
import { ReleaseTypeField } from "./comp/ReleaseTypeField"
import { TitleField } from "./comp/TitleField"
import { ReleaseFormSchema } from "./schema"
import type { ReleaseFormInput } from "./schema"

const styles = stylex.create({
	dateField: {
		display: "grid",
		gridTemplateColumns: "repeat(3, minmax(0, 1fr))",
		columnGap: px[8],
	},
	actions: { marginTop: px[48] },
})

type Props = EntityFormProps<ReleaseFormInput["data"]>

function FormContent(props: Props) {
	const { t } = useLingui()
	const form = createForm({
		schema: ReleaseFormSchema,
		initialInput: untrack(() =>
			props.type === "edit" ? props.initialInput : undefined,
		) ?? { data: { discs: [{ name: "" }] } },
	})

	const links = useArrayField(form, { path: ["data", "links"] })

	if (import.meta.env.DEV) {
		createEffect(() => {
			const val = getInput(form)
			console.log(val)
		})
	}

	const handleSubmitClick = () => {
		if (import.meta.env.DEV) {
			const errs = getDeepErrors(form)
			console.log(errs)
		}
	}

	const { handleSubmit, isSubmitting, submissionError } =
		createEntityFormSubmit({
			form,
			entityType: "Release",
			target: props,
			mutations: {
				create: createReleaseMutation,
				submit: updateReleaseMutation,
				update: updateReleasePendingCorrectionMutation,
			},
		})

	const dateFields = [
		{
			key: "release_date",
			get label() {
				return t`Release date`
			},
		},
		{
			key: "recording_date_start",
			get label() {
				return t`Recording start`
			},
		},
		{
			key: "recording_date_end",
			get label() {
				return t`Recording end`
			},
		},
	] as const

	return (
		<Form
			of={form}
			onSubmit={handleSubmit}
		>
			<div {...stylex.attrs(formLayout.grid)}>
				<div {...stylex.attrs(formLayout.main, formLayout.fields)}>
					<TitleField of={form} />
					<ReleaseTypeField of={form} />
					<LocalizedTitlesField of={form} />
				</div>

				<div {...stylex.attrs(formLayout.wide, formLayout.fields)}>
					<For each={dateFields}>
						{(it) => (
							<div {...stylex.attrs(styles.dateField)}>
								<label {...stylex.attrs(formStyles.label, formLayout.full)}>
									{it.label}
								</label>
								<Field
									of={form}
									path={["data", it.key]}
								>
									{(field) => (
										<>
											<DateWithPrecision
												value={field.input}
												setValue={field.onInput}
											/>
											<For each={field.errors}>
												{(error) => (
													<FormComp.ErrorMessage styles={formLayout.full}>
														{error}
													</FormComp.ErrorMessage>
												)}
											</For>
										</>
									)}
								</Field>
							</div>
						)}
					</For>
				</div>

				<div {...stylex.attrs(formLayout.main, formLayout.fields)}>
					<ReleaseArtistsField of={form} />
					<ReleaseCatalogNumbersField of={form} />
					<ReleaseEventsField of={form} />
					<ReleaseTracksField of={form} />
					<ReleaseCreditsField of={form} />
					<ExternalLinksField field={links} />
				</div>

				<Field
					of={form}
					path={["description"]}
				>
					{(field) => (
						<InputField.Root styles={formLayout.wide}>
							<InputField.Label>{t`Correction Description`}</InputField.Label>
							<InputField.Textarea
								{...field.props}
								value={field.input}
							/>

							<For each={field.errors}>
								{(error) => <InputField.Error>{error}</InputField.Error>}
							</For>
						</InputField.Root>
					)}
				</Field>
				<CorrectionSubmissionError error={submissionError()} />
			</div>
			<FormActionBar
				submitting={isSubmitting()}
				disabled={isSubmitting()}
				styles={styles.actions}
				onSubmit={handleSubmitClick}
			/>
		</Form>
	)
}

export function EditReleasePage(props: Props): JSX.Element {
	const { t } = useLingui()
	return (
		<FormPageLayout
			title={props.type === "new" ? "Create Release" : t`Edit Release`}
		>
			<FormContent {...props} />
		</FormPageLayout>
	)
}
