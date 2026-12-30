import type { Label } from "@thc/api"
import type { Meta, StoryObj } from "storybook-solidjs-vite"

import { DateRange } from "~/domain/shared"
import { withStoryApi } from "~/storybook/api"
import { withEntityDetailStoryState } from "~/storybook/entityDetail"
import { StoryLayout, withStoryRouter } from "~/utils/adapter/storybook"
import { createEntityEdit } from "~/view/correction/model"
import { mockBaselineEdit } from "~/view/entity/test/editor"

import { EditLabelPage } from "."

const LABEL: Label = {
	id: 9,
	name: "Rolling Contact",
	search_terms: ["ローリング・コンタクト"],
	links: [],
	founders: [
		{ id: 18, name: "Rolling Contact" },
		{ id: 41, name: "天音" },
	],
	localized_names: [],
	founded_date: { precision: "Month", value: "2008-01-01" },
	dissolved_date: null,
}

const dates = { start: LABEL.founded_date, end: LABEL.dissolved_date }
const edit = mockBaselineEdit({
	name: LABEL.name,
	search_terms: LABEL.search_terms,
	dates,
	links: LABEL.links,
	localized_names: [],
	founders: LABEL.founders.map((founder) => founder.id),
})
const initialData = {
	name: LABEL.name,
	search_terms: LABEL.search_terms,
	founders: LABEL.founders,
	localized_names: [],
	dates: DateRange.toInput(dates),
	links: [],
}
const meta = {
	title: "View/Label/Edit",
	component: EditLabelPage,
	decorators: [
		withEntityDetailStoryState,
		withStoryRouter,
		withStoryApi({
			"/api/languages": Response.json({ status: "Ok", data: [] }),
		}),
	],
	parameters: { layout: StoryLayout.FullScreen },
	args: { type: "edit", ...createEntityEdit(LABEL.id, edit, initialData) },
} satisfies Meta<typeof EditLabelPage>

export default meta
type Story = StoryObj<typeof meta>
export const Default: Story = {}
