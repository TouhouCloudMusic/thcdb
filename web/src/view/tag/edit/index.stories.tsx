import { createForm } from "@formisch/solid"
import type { Meta, StoryObj } from "storybook-solidjs-vite"

import { withEntityDetailStoryState } from "~/storybook/entityDetail"
import { StoryLayout, withStoryRouter } from "~/utils/adapter/storybook"
import { createEntityEdit } from "~/view/correction/model"
import { mockBaselineEdit } from "~/view/entity/test/editor"

import { EditTagPage } from "."
import { TagFormDesc } from "./comp/TagFormActions"
import { TagFormProvider } from "./context"
import { createTagEditor } from "./load"
import { TagFormSchema } from "./schema"

const TAG_ID = 72
const edit = mockBaselineEdit({
	name: "Touhou arrangement",
	type: "Scene",
	short_description: "东方音乐改编作品。",
	description: "基于东方 Project 原曲的同人音乐。",
	alternative_names: ["東方アレンジ"],
	relations: [],
})
const entityEdit = createEntityEdit(
	TAG_ID,
	edit,
	createTagEditor(TAG_ID, undefined).prepare(edit).data,
)
const meta = {
	title: "View/Tag/Edit",
	component: EditTagPage,
	decorators: [withEntityDetailStoryState, withStoryRouter],
	parameters: { layout: StoryLayout.FullScreen },
	args: { type: "edit", ...entityEdit },
} satisfies Meta<typeof EditTagPage>

export default meta
type Story = StoryObj<typeof meta>
export const Default: Story = {}

function SubmissionErrorSection() {
	const form = createForm({
		schema: TagFormSchema,
		initialInput: entityEdit.initialInput,
	})
	return (
		<TagFormProvider value={{ formStore: form, tagId: TAG_ID }}>
			<TagFormDesc
				error={{
					status: "Err",
					kind: "InvalidInput",
					message: "Failed to save the correction.",
				}}
			/>
		</TagFormProvider>
	)
}

export const SubmissionError: Story = {
	render: () => <SubmissionErrorSection />,
	parameters: { layout: StoryLayout.Padded },
}
