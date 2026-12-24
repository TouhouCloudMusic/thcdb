import { createForm } from "@formisch/solid"
import type { Tag } from "@thc/api"
import type { Meta, StoryObj } from "storybook-solidjs-vite"

import { withEntityDetailStoryState } from "~/storybook/entityDetail"
import { StoryLayout, withStoryRouter } from "~/utils/adapter/storybook"
import { createEntityEdit } from "~/view/correction/model"
import { mockCorrectionEdit } from "~/view/entity/test/editor"

import { EditTagPage } from "."
import { TagFormDesc } from "./comp/TagFormActions"
import { TagFormProvider } from "./context"
import { TagFormSchema } from "./schema"

const TAG: Tag = {
	id: 72,
	name: "Touhou arrangement",
	type: "Scene",
	short_description: "东方音乐改编作品。",
	description: "基于东方 Project 原曲的同人音乐。",
	alt_names: [{ id: 1, name: "東方アレンジ" }],
	relations: [],
}

const candidate = {
	name: TAG.name,
	type: TAG.type,
	description: TAG.description,
	short_description: TAG.short_description,
	alt_names: ["東方アレンジ"],
	relations: [],
}
const entityEdit = createEntityEdit(
	TAG.id,
	mockCorrectionEdit(candidate),
	candidate,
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
		<TagFormProvider value={{ formStore: form, tagId: TAG.id }}>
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
