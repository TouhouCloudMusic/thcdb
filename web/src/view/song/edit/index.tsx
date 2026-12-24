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
import { createEffect, Show, untrack } from "solid-js"

import { InputField } from "~/component/atomic/form/Input"
import { FormActionBar } from "~/component/form"
import { ExternalLinksField } from "~/component/form/ExternalLinksField"
import { useArrayField } from "~/component/form/useArrayField"
import {
	createSongMutation,
	updateSongMutation,
	updateSongPendingCorrectionMutation,
} from "~/hey-api/@tanstack/solid-query.gen"
import { FormPageLayout } from "~/layout/FormPageLayout"
import { formLayout } from "~/style/formLayout"
import type { EntityFormProps } from "~/view/correction/model"
import { CorrectionSubmissionError } from "~/view/correction/submission/CorrectionSubmissionError"
import { createEntityFormSubmit } from "~/view/correction/submission/form"

import { SongArtistsField } from "./comp/SongArtistsField"
import { SongCreditsField } from "./comp/SongCreditsField"
import { SongLanguagesField } from "./comp/SongLanguagesField"
import { SongLocalizedTitlesField } from "./comp/SongLocalizedTitlesField"
import { SongRelationsField } from "./comp/SongRelationsField"
import { SongTitleField } from "./comp/SongTitleField"
import { SongFormSchema } from "./schema"
import type { SongFormInput } from "./schema"

type Props = EntityFormProps<SongFormInput["data"]>

function FormContent(props: Props) {
	const { t } = useLingui()
	const form = createForm({
		schema: SongFormSchema,
		initialInput: untrack(() =>
			props.type === "edit" ? props.initialInput : undefined,
		) ?? { data: { links: [] } },
	})

	const links = useArrayField(form, { path: ["data", "links"] })

	if (import.meta.env.DEV) {
		createEffect(() => {
			const val = getInput(form)
			console.log(val)
		})
	}

	const { handleSubmit, isSubmitting, submissionError } =
		createEntityFormSubmit({
			form,
			entityType: "Song",
			target: props,
			mutations: {
				create: createSongMutation,
				submit: updateSongMutation,
				update: updateSongPendingCorrectionMutation,
			},
		})

	return (
		<Form
			of={form}
			onSubmit={handleSubmit}
		>
			<div {...stylex.attrs(formLayout.grid)}>
				<SongTitleField
					of={form}
					styles={formLayout.main}
				/>
				<div {...stylex.attrs(formLayout.main, formLayout.fields)}>
					<SongArtistsField of={form} />
					<SongLanguagesField of={form} />
					<SongLocalizedTitlesField of={form} />
					<SongCreditsField of={form} />
					<ExternalLinksField field={links} />
				</div>
				<SongRelationsField
					of={form}
					currentSongId={props.type === "edit" ? props.entityId : undefined}
					styles={formLayout.side}
				/>
				<Show when={props.type === "edit"}>
					<Field
						of={form}
						path={["description"]}
					>
						{(field) => (
							<InputField.Root styles={formLayout.full}>
								<InputField.Label>{t`Correction Description`}</InputField.Label>
								<InputField.Textarea
									{...field.props}
									value={field.input}
								/>
								<InputField.Error>{field.errors?.[0]}</InputField.Error>
							</InputField.Root>
						)}
					</Field>
				</Show>
				<CorrectionSubmissionError error={submissionError()} />
			</div>
			<FormActionBar
				submitting={isSubmitting()}
				disabled={isSubmitting()}
				onSubmit={() => {
					if (import.meta.env.DEV) {
						const errs = getDeepErrors(form)
						console.log(errs)
					}
				}}
			/>
		</Form>
	)
}

export function EditSongPage(props: Props): JSX.Element {
	const { t } = useLingui()
	return (
		<FormPageLayout title={props.type === "new" ? "Create Song" : t`Edit Song`}>
			<FormContent {...props} />
		</FormPageLayout>
	)
}
