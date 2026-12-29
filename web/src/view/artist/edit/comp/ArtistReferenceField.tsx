import { useLingui } from "@lingui/solid/macro"
import * as stylex from "@stylexjs/stylex"
import type { Artist, ArtistCommonFilter } from "@thc/api"
import { Pencil1Icon } from "@thc/icons/radix"

import { ReferenceValue } from "~/component/form/ReferenceValue"
import { ArtistSearchDialog } from "~/component/form/SearchDialog"
import type { FieldBinding } from "~/component/form/types"
import type { Reference } from "~/domain/shared/reference"
import type { SimpleArtist } from "~/hey-api"
import { px } from "~/style/tokens.stylex"

const styles = stylex.create({
	icon: { width: px[16], height: px[16] },
})

export type ArtistSearchProps = {
	filter: (artist: Artist) => boolean
	queryFilter: ArtistCommonFilter
	disabled?: boolean
}

export function ArtistReferenceField(
	props: ArtistSearchProps & {
		field: FieldBinding<Reference<SimpleArtist>>
	},
) {
	const { t } = useLingui()

	return (
		<ReferenceValue
			group="artists"
			value={props.field.input}
			empty={<span></span>}
			invalidAction={
				<ArtistSearchDialog
					onSelect={props.field.onInput}
					filter={props.filter}
					queryFilter={props.queryFilter}
					disabled={props.disabled}
					icon={
						<Pencil1Icon
							aria-label={t`Search Artist`}
							{...stylex.attrs(styles.icon)}
						/>
					}
				/>
			}
		>
			{(value) => <span>{value().name}</span>}
		</ReferenceValue>
	)
}
