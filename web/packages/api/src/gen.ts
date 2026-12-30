export type paths = {
    "/{entity_type}/{id}/collections": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["entity_user_collections"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/{entity_type}/{id}/corrections": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["entity_corrections"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/{entity_type}/{id}/tag-vote": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put: operations["vote_tag"];
        post?: never;
        delete: operations["delete_vote"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/{entity_type}/{id}/tags": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["get_tags"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/{entity_type}/{id}/visit": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["record_visit"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/{target_type}/{id}/comments": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_entity_comments"];
        put?: never;
        post: operations["create_entity_comment"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/{target_type}/{id}/rating": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put: operations["set_rating"];
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/admin/user/{id}/roles": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put: operations["set_user_roles"];
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/admin/users": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["admin_users"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/artist": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_many_artist"];
        put?: never;
        post: operations["create_artist"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/artist/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_artist_by_id"];
        put?: never;
        post: operations["upsert_artist_correction"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/artist/{id}/appearances": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_artist_appearances"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/artist/{id}/correction/{correction_id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["update_artist_pending_correction"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/artist/{id}/credits": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["get_artist_credits"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/artist/{id}/discographies": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_artist_discographies_by_type"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/artist/{id}/discographies/init": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_artist_discographies_init"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/artist/{id}/profile-image": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["get_artist_profile_image_metadata"];
        put?: never;
        post: operations["upload_artist_profile_image"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/artist/explore": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["explore_artist"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/avatar": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["upload_avatar"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/collection": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["create_user_collection"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/collection/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["user_collection_detail"];
        put: operations["update_user_collection"];
        post?: never;
        delete: operations["delete_user_collection"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/collection/{id}/items": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["user_collection_items"];
        put?: never;
        post: operations["create_user_collection_item"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/collection/{id}/items/{item_id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post?: never;
        delete: operations["delete_user_collection_item"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/collection/{id}/items/reorder": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["reorder_user_collection_items"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/collections/public": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["public_user_collections"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/collections/search": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["search_user_collections"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/comment/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post?: never;
        delete: operations["delete_comment"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/correction/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["get_correction"];
        put?: never;
        post: operations["moderate_correction"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/correction/{id}/diff": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["get_correction_diff"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/correction/{id}/submissions": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["get_correction_submissions"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/correction/{id}/subscription": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["set_correction_subscription"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/correction/{id1}/compare/{id2}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["compare_corrections"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/correction/edit/{entity_type}/{entity_id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["get_correction_edit_data"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/correction/edit/{entity_type}/{entity_id}/preview": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["preview_correction"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/credit-role": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["create_credit_role"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/credit-role/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_credit_role_by_id"];
        put?: never;
        post: operations["upsert_credit_role_correction"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/credit-role/{id}/correction/{correction_id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["update_credit_role_pending_correction"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/credit-role/summary": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_many_credit_roles_summary"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/editable-user-roles": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["editable_user_roles"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/event": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_event_by_keyword"];
        put?: never;
        post: operations["create_event"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/event/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_event_by_id"];
        put?: never;
        post: operations["upsert_event_correction"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/event/{id}/correction/{correction_id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["update_event_pending_correction"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/event/explore": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["explore_event"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/forgot-password": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["forgot_password"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/health_check": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["health_check"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/home": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["get_home"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/image-queue": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["pending_image_queue"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/image-queue/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["image_queue_detail"];
        put?: never;
        post: operations["moderate_image_queue"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/image-queue/{id}/subscription": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["set_image_queue_subscription"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/image-queue/pending-count": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["pending_image_queue_count"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/label": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_label_by_keyword"];
        put?: never;
        post: operations["create_label"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/label/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_label_by_id"];
        put?: never;
        post: operations["upsert_label_correction"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/label/{id}/correction/{correction_id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["update_label_pending_correction"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/label/explore": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["explore_label"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/languages": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["language_list"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/notifications": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["list_notifications"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/notifications/{notification_id}/read": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["mark_read"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/notifications/{notification_id}/saved": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put: operations["save_notification"];
        post?: never;
        delete: operations["unsave_notification"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/notifications/{notification_id}/unread": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["mark_unread"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/notifications/read-all": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["read_all"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/notifications/unread-count": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["unread_count"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/profile": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["profile"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/profile-banner": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["upload_profile_banner"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/profile/{name}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["profile_with_name"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/profile/{name}/follow": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["follow_user"];
        delete: operations["unfollow_user"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/profile/{name}/image-queue": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["profile_image_queue_with_name"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/profile/bio": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["update_bio"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/profile/followed-collections": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["followed_user_collections"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/profile/image-queue": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["profile_image_queue"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/public/image/{object_key}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["get_image"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/release": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_release_by_keyword"];
        put?: never;
        post: operations["create_release"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/release/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_release_by_id"];
        put?: never;
        post: operations["update_release"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/release/{id}/correction/{correction_id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["update_release_pending_correction"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/release/{id}/cover-art": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["get_release_cover_art_metadata"];
        put?: never;
        post: operations["upload_release_cover_art"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/release/explore": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["explore_release"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/resend-verification-email": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["resend_verification_email"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/reset-password": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["reset_password"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/search": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["search_all"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/search/artist": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["search_artist"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/search/event": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["search_event"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/search/label": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["search_label"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/search/release": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["search_release"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/search/song": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["search_song"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/search/tag": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["search_tag"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/sign-in": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["sign_in"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/sign-out": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["sign_out"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/sign-up": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["sign_up"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/song": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_song_by_keyword"];
        put?: never;
        post: operations["create_song"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/song-lyrics": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_one_song_lyrics"];
        put?: never;
        post: operations["create_song_lyrics"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/song-lyrics/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_song_lyrics_by_id"];
        put?: never;
        post: operations["update_song_lyrics"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/song-lyrics/{id}/correction/{correction_id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["update_song_lyrics_pending_correction"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/song-lyrics/many": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_many_song_lyrics"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/song/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_song_by_id"];
        put?: never;
        post: operations["update_song"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/song/{id}/correction/{correction_id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_song_pending_correction"];
        put?: never;
        post: operations["update_song_pending_correction"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/song/explore": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["explore_song"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/tag": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_tag_by_keyword"];
        put?: never;
        post: operations["create_tag"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/tag/{id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_tag_by_id"];
        put?: never;
        post: operations["upsert_tag_correction"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/tag/{id}/correction/{correction_id}": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["update_tag_pending_correction"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/tag/{id}/entities": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["find_tag_entities"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/tag/explore": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["explore_tag"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/user-collections/{id}/follow": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["follow_user_collection"];
        delete: operations["unfollow_user_collection"];
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/user-events/stream": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["stream_user_events"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/user-roles": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["user_roles"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/user/{username}/collections": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get: operations["user_collections"];
        put?: never;
        post?: never;
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/verify-email": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["verify_email"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
    "/verify-reset-code": {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        get?: never;
        put?: never;
        post: operations["verify_reset_code"];
        delete?: never;
        options?: never;
        head?: never;
        patch?: never;
        trace?: never;
    };
};
export type webhooks = Record<string, never>;
export type components = {
    schemas: {
        AlternativeName: {
            /** Format: int32 */
            id: number;
            name: string;
        };
        Artist: {
            /** @description Artists with their own page that are aliases of this artist */
            aliases?: components["schemas"]["SimpleArtist"][];
            artist_type: components["schemas"]["ArtistType"];
            current_location?: components["schemas"]["Location"];
            end_date?: null | components["schemas"]["DateWithPrecision"];
            /** Format: int32 */
            id: number;
            links?: string[];
            localized_names?: components["schemas"]["LocalizedName"][];
            /** @description The groups an individual belongs to or the members of a group. */
            memberships?: components["schemas"]["Membership"][];
            name: string;
            /** @description Profile image of artist */
            profile_image_url?: string | null;
            start_date?: null | components["schemas"]["DateWithPrecision"];
            start_location?: components["schemas"]["Location"];
            /** @description Aliases without own page */
            text_aliases?: string[];
        };
        ArtistCommonFilter: {
            artist_type?: components["schemas"]["ArtistType"][];
            exclusion?: number[];
        };
        ArtistCredit: {
            /** Format: int32 */
            artist_id: number;
            credit_name?: null | components["schemas"]["NonBlankString"];
            join_phrase?: string | null;
        };
        ArtistCredits: {
            next_cursor?: string | null;
            release: components["schemas"]["Credit"][];
            song: components["schemas"]["ArtistSongCredit"][];
        };
        /** @enum {string} */
        ArtistCreditScope: "all" | "release" | "song";
        /** @enum {string} */
        ArtistCreditSort: "newest" | "oldest";
        ArtistListItem: {
            artist_type: components["schemas"]["ArtistType"];
            current_location: components["schemas"]["Location"];
            /** Format: int32 */
            id: number;
            name: string;
            profile_image_url?: string | null;
        };
        ArtistProfileImageFormData: {
            /** Format: binary */
            data: string;
            description: string;
        };
        ArtistSongCredit: {
            /** Format: int32 */
            primary_release_id?: number | null;
            releases: components["schemas"]["ArtistSongCreditRelease"][];
            roles: components["schemas"]["CreditRoleRef"][];
            /** Format: int32 */
            song_id: number;
            title: string;
        };
        ArtistSongCreditRelease: {
            disc?: null | components["schemas"]["Disc"];
            release_date?: null | components["schemas"]["DateWithPrecision"];
            /** Format: int32 */
            release_id: number;
            title: string;
            track_number?: string | null;
        };
        ArtistSummary: {
            artist_type: components["schemas"]["ArtistType"];
            /** Format: int32 */
            id: number;
            name: string;
            profile_image_url?: string | null;
        };
        /** @enum {string} */
        ArtistType: "Solo" | "Multiple" | "Unknown";
        AuthCredential: {
            password: string;
            username: string;
        };
        CatalogNumber: {
            catalog_number: string;
            label?: null | components["schemas"]["SimpleLabel"];
        };
        CatalogNumberInput: {
            catalog_number: string;
            /** Format: int32 */
            label_id?: number | null;
        };
        CollectionReference: {
            /** Format: int32 */
            id: number;
            /** @enum {string} */
            state: "Available";
            title: string;
        } | {
            /** @enum {string} */
            state: "Deleted";
        } | {
            /** @enum {string} */
            state: "Restricted";
        };
        Comment: {
            author: components["schemas"]["CommentAuthor"];
            content?: string | null;
            /** Format: date-time */
            created_at: string;
            /** Format: int32 */
            id: number;
            /** Format: int32 */
            in_reply_to_comment_id?: number | null;
            state: components["schemas"]["CommentState"];
            /** Format: date-time */
            updated_at: string;
        };
        CommentAuthor: {
            avatar_url?: string | null;
            /** Format: int32 */
            id: number;
            name: string;
        };
        CommentPage: {
            /** Format: int64 */
            active_count: number;
            items: components["schemas"]["Comment"][];
            /** Format: int32 */
            next_cursor?: number | null;
        };
        CommentPreview: {
            actor: components["schemas"]["UserSummary"];
            content: string;
            /** Format: date-time */
            created_at: string;
            /** Format: int32 */
            id: number;
            /** @enum {string} */
            state: "Visible";
        } | {
            actor: components["schemas"]["UserSummary"];
            /** Format: date-time */
            created_at: string;
            /** @enum {string} */
            state: "Deleted";
        };
        /** @enum {string} */
        CommentState: "Active" | "Deleted";
        ConflictGroup_ArtistEditField: {
            fields: ("name" | "artist_type" | "aliases" | "text_aliases" | "dates" | "links" | "localized_names" | "start_location" | "current_location" | "memberships")[];
        };
        ConflictGroup_CreditRoleEditField: {
            fields: ("name" | "short_description" | "description" | "inherits")[];
        };
        ConflictGroup_EventEditField: {
            fields: ("name" | "description" | "short_description" | "dates" | "location" | "alternative_names" | "links")[];
        };
        ConflictGroup_LabelEditField: {
            fields: ("name" | "dates" | "founders" | "localized_names" | "search_terms" | "links")[];
        };
        ConflictGroup_ReleaseEditField: {
            fields: ("title" | "release_type" | "release_date" | "recording_period" | "artists" | "catalog_numbers" | "credits" | "discs" | "release_events" | "localized_titles" | "search_terms" | "links" | "tracks")[];
        };
        ConflictGroup_SongEditField: {
            fields: ("title" | "artists" | "credits" | "languages" | "localized_titles" | "search_terms" | "links" | "relations")[];
        };
        ConflictGroup_SongLyricsEditField: {
            fields: ("content" | "is_main")[];
        };
        ConflictGroup_TagEditField: {
            fields: ("name" | "type" | "short_description" | "description" | "alternative_names" | "relations")[];
        };
        /** @enum {string} */
        CorrectionDecision: "Approve" | "Close";
        CorrectionDetail: {
            comments: components["schemas"]["CommentPage"];
            /** Format: date-time */
            created_at: string;
            /** Format: int32 */
            entity_id: number;
            entity_name: string;
            entity_type: components["schemas"]["EntityType"];
            /** Format: date-time */
            handled_at?: string | null;
            /** Format: int32 */
            id: number;
            /** @description Whether the querist subscribes to this correction. `None` if querist is not signed in. */
            is_subscribed?: boolean | null;
            /** Format: int64 */
            latest_submission_id: number;
            proposed_changes: components["schemas"]["CorrectionDiffEntry"][];
            review: null | components["schemas"]["PendingReview"];
            status: components["schemas"]["CorrectionStatus"];
            type: components["schemas"]["CorrectionType"];
            users: components["schemas"]["CorrectionParticipant"][];
        };
        CorrectionDiff: {
            /** Format: int32 */
            base_correction_id?: number | null;
            /** Format: int64 */
            base_submission_id?: number | null;
            changes: components["schemas"]["CorrectionDiffEntry"][];
            /** Format: int32 */
            entity_id: number;
            entity_type: components["schemas"]["EntityType"];
            /** Format: int32 */
            target_correction_id: number;
            /** Format: int64 */
            target_submission_id: number;
        };
        CorrectionDiffEntry: {
            after?: unknown;
            before?: unknown;
            path: string;
        };
        CorrectionEditData: components["schemas"]["CorrectionEditMode"] & {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            references: components["schemas"]["CorrectionEditReferences"];
        };
        CorrectionEditMode: {
            initial?: {
                [key: string]: unknown;
            };
            /** @enum {string} */
            kind: "New";
        } | {
            description: string;
            initial: unknown;
            /** @enum {string} */
            kind: "Edit";
            submission: components["schemas"]["SubmissionRef"];
        } | {
            changes: components["schemas"]["CorrectionDiffEntry"][];
            description: string;
            /** @enum {string} */
            kind: "Outdated";
            merge: components["schemas"]["CorrectionMerge"];
            proposed_changes: components["schemas"]["CorrectionDiffEntry"][];
            submission: components["schemas"]["SubmissionRef"];
            upstream_changes: components["schemas"]["CorrectionDiffEntry"][];
        };
        CorrectionEditReferences: {
            artists: components["schemas"]["EditReference_NamedReference"][];
            events: components["schemas"]["EditReference_NamedReference"][];
            labels: components["schemas"]["EditReference_NamedReference"][];
            languages: components["schemas"]["EditReference_Language"][];
            roles: components["schemas"]["EditReference_NamedReference"][];
            songs: components["schemas"]["EditReference_SongRef"][];
            tags: components["schemas"]["EditReference_NamedReference"][];
        };
        CorrectionHistoryItem: {
            author: components["schemas"]["UserSummary"];
            /** Format: date-time */
            created_at: string;
            description: string;
            /** Format: date-time */
            handled_at?: string | null;
            /** Format: int32 */
            id: number;
            type: components["schemas"]["CorrectionType"];
        };
        CorrectionMerge: {
            conflicts: components["schemas"]["ConflictGroup_ArtistEditField"][];
            /** @enum {string} */
            entity_type: "Artist";
            merged: components["schemas"]["MergedArtist"];
        } | {
            conflicts: components["schemas"]["ConflictGroup_LabelEditField"][];
            /** @enum {string} */
            entity_type: "Label";
            merged: components["schemas"]["MergedLabel"];
        } | {
            conflicts: components["schemas"]["ConflictGroup_ReleaseEditField"][];
            /** @enum {string} */
            entity_type: "Release";
            merged: components["schemas"]["MergedRelease"];
        } | {
            conflicts: components["schemas"]["ConflictGroup_SongEditField"][];
            /** @enum {string} */
            entity_type: "Song";
            merged: components["schemas"]["MergedSong"];
        } | {
            conflicts: components["schemas"]["ConflictGroup_TagEditField"][];
            /** @enum {string} */
            entity_type: "Tag";
            merged: components["schemas"]["MergedTag"];
        } | {
            conflicts: components["schemas"]["ConflictGroup_EventEditField"][];
            /** @enum {string} */
            entity_type: "Event";
            merged: components["schemas"]["MergedEvent"];
        } | {
            conflicts: components["schemas"]["ConflictGroup_SongLyricsEditField"][];
            /** @enum {string} */
            entity_type: "SongLyrics";
            merged: components["schemas"]["MergedSongLyrics"];
        } | {
            conflicts: components["schemas"]["ConflictGroup_CreditRoleEditField"][];
            /** @enum {string} */
            entity_type: "CreditRole";
            merged: components["schemas"]["MergedCreditRole"];
        };
        /** @enum {string} */
        CorrectionModerationAction: "Approved" | "Closed";
        CorrectionParticipant: {
            /** Format: int32 */
            id: number;
            name: string;
            role: components["schemas"]["CorrectionRole"];
        };
        /** @enum {string} */
        CorrectionRole: "Author" | "Moderator";
        /** @enum {string} */
        CorrectionSortField: "created_at" | "updated_at";
        /** @enum {string} */
        CorrectionStatus: "Pending" | "Approved" | "Closed";
        CorrectionSubmissionSummary: {
            author: components["schemas"]["UserSummary"];
            description: string;
            /** Format: int64 */
            submission_id: number;
            /** Format: date-time */
            submitted_at: string;
        };
        CorrectionSubmitResult: {
            /** Format: int32 */
            correction_id: number;
            /** Format: int32 */
            entity_id: number;
        };
        /** @enum {string} */
        CorrectionType: "Create" | "Update" | "Delete";
        CreateCorrectionRequest_NewArtist: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                /** @description List of id of artist aliases */
                aliases?: number[] | null;
                artist_type: components["schemas"]["ArtistType"];
                current_location?: null | components["schemas"]["Location"];
                dates?: null | components["schemas"]["DateRange"];
                links?: null | components["schemas"]["Links"];
                localized_names?: components["schemas"]["NewLocalizedName"][] | null;
                /** @description The groups an individual belongs to or the members of a group. */
                memberships?: components["schemas"]["NewMembership"][] | null;
                name: components["schemas"]["EntityIdent"];
                start_location?: null | components["schemas"]["Location"];
                /** @description Aliases without own page */
                text_aliases?: components["schemas"]["EntityIdent"][] | null;
            };
            description: string;
        };
        CreateCorrectionRequest_NewCreditRole: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                description?: string | null;
                name: components["schemas"]["EntityIdent"];
                short_description?: string | null;
                super_roles?: number[] | null;
            };
            description: string;
        };
        CreateCorrectionRequest_NewEvent: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                alternative_names?: components["schemas"]["EntityIdent"][] | null;
                dates?: null | components["schemas"]["EventDates"];
                description?: string | null;
                links?: null | components["schemas"]["Links"];
                location?: null | components["schemas"]["Location"];
                name: components["schemas"]["EntityIdent"];
                short_description?: string | null;
            };
            description: string;
        };
        CreateCorrectionRequest_NewLabel: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                dates?: null | components["schemas"]["DateRange"];
                founders?: number[] | null;
                links?: null | components["schemas"]["Links"];
                localized_names?: components["schemas"]["NewLocalizedName"][] | null;
                name: components["schemas"]["EntityIdent"];
                search_terms?: string[] | null;
            };
            description: string;
        };
        CreateCorrectionRequest_NewRelease: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                artists: components["schemas"]["ArtistCredit"][];
                catalog_numbers: components["schemas"]["CatalogNumberInput"][];
                credits: components["schemas"]["CreditInput"][];
                discs: components["schemas"]["DiscInput"][];
                links: components["schemas"]["Links"];
                localized_titles: components["schemas"]["NewLocalizedTitle"][];
                recording_period?: null | components["schemas"]["DateRange"];
                release_date?: null | components["schemas"]["DateWithPrecision"];
                release_events: number[];
                release_type: components["schemas"]["ReleaseType"];
                search_terms?: string[] | null;
                title: components["schemas"]["EntityIdent"];
                tracks: components["schemas"]["TrackInput"][];
            };
            description: string;
        };
        CreateCorrectionRequest_NewSong: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                artists?: components["schemas"]["ArtistCredit"][] | null;
                credits?: components["schemas"]["NewSongCredit"][] | null;
                languages?: number[] | null;
                links?: null | components["schemas"]["Links"];
                localized_titles?: components["schemas"]["NewLocalizedName"][] | null;
                relations?: components["schemas"]["NewSongRelation"][] | null;
                search_terms?: string[] | null;
                title: components["schemas"]["EntityIdent"];
            };
            description: string;
        };
        CreateCorrectionRequest_NewSongLyricsEdit: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                content: string;
                is_main: boolean;
            };
            description: string;
        };
        CreateCorrectionRequest_NewTag: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                alternative_names?: components["schemas"]["EntityIdent"][] | null;
                description?: string | null;
                name: components["schemas"]["EntityIdent"];
                relations?: components["schemas"]["NewTagRelation"][] | null;
                short_description?: string | null;
                type: components["schemas"]["TagType"];
            };
            description: string;
        };
        CreateEntityCommentRequest: {
            content: string;
            /** Format: int32 */
            in_reply_to_comment_id?: number | null;
            /** Format: int32 */
            read_through_comment_id?: number | null;
        };
        CreateUserCollectionItemRequest: {
            description?: string | null;
            /** Format: int32 */
            entity_id: number;
            entity_type: components["schemas"]["UserCollectionItemEntityType"];
        };
        Credit: components["schemas"]["Discography"] & {
            roles: components["schemas"]["CreditRoleRef"][];
        };
        CreditedArtist: {
            credit_name?: string | null;
            /** Format: int32 */
            id: number;
            join_phrase?: string | null;
            name: string;
        };
        CreditInput: {
            /** Format: int32 */
            artist_id: number;
            on?: number[] | null;
            /** Format: int32 */
            role_id: number;
        };
        CreditRole: {
            description: string;
            /** Format: int32 */
            id: number;
            name: string;
            short_description: string;
        };
        CreditRoleRef: {
            /** Format: int32 */
            id: number;
            name: string;
        };
        CreditRoleSummary: {
            /** Format: int32 */
            id: number;
            name: string;
            short_description: string;
        };
        CurrentImageMetadata: {
            /** Format: date-time */
            uploaded_at: string;
            uploaded_by: components["schemas"]["UserSummary"];
        };
        CursorResponse_Discography: {
            items: {
                artist: components["schemas"]["CreditedArtist"][];
                cover_url?: string | null;
                release_date?: null | components["schemas"]["DateWithPrecision"];
                /** Format: int32 */
                release_id: number;
                release_type: components["schemas"]["ReleaseType"];
                title: string;
            }[];
            /** Format: int32 */
            next_cursor?: number | null;
        };
        CursorResponse_PendingImageQueueItem: {
            items: {
                /** Format: date-time */
                created_at: string;
                created_by: components["schemas"]["UserSummary"];
                /** Format: int32 */
                id: number;
                /** Format: int32 */
                image_id?: number | null;
                image_url?: string | null;
                status: components["schemas"]["ImageQueueStatus"];
                target?: null | components["schemas"]["ImageQueueListTarget"];
            }[];
            /** Format: int32 */
            next_cursor?: number | null;
        };
        CursorResponse_SearchResult_ArtistListItem: {
            items: {
                item: {
                    artist_type: components["schemas"]["ArtistType"];
                    current_location: components["schemas"]["Location"];
                    /** Format: int32 */
                    id: number;
                    name: string;
                    profile_image_url?: string | null;
                };
                matched_name?: string | null;
            }[];
            /** Format: int32 */
            next_cursor?: number | null;
        };
        CursorResponse_SearchResult_EventListItem: {
            items: {
                item: {
                    end_date?: null | components["schemas"]["DateWithPrecision"];
                    /** Format: int32 */
                    id: number;
                    location: components["schemas"]["Location"];
                    name: string;
                    short_description: string;
                    start_date?: null | components["schemas"]["DateWithPrecision"];
                };
                matched_name?: string | null;
            }[];
            /** Format: int32 */
            next_cursor?: number | null;
        };
        CursorResponse_SearchResult_LabelListItem: {
            items: {
                item: {
                    founded_date?: null | components["schemas"]["DateWithPrecision"];
                    founders: components["schemas"]["SimpleArtist"][];
                    /** Format: int32 */
                    id: number;
                    localized_names: components["schemas"]["LocalizedName"][];
                    name: string;
                };
                matched_name?: string | null;
            }[];
            /** Format: int32 */
            next_cursor?: number | null;
        };
        CursorResponse_SearchResult_ReleaseListItem: {
            items: {
                item: {
                    artists: components["schemas"]["CreditedArtist"][];
                    catalog_numbers: string[];
                    cover_art_url?: string | null;
                    /** Format: int32 */
                    id: number;
                    release_date?: null | components["schemas"]["DateWithPrecision"];
                    release_type: components["schemas"]["ReleaseType"];
                    title: string;
                };
                matched_name?: string | null;
            }[];
            /** Format: int32 */
            next_cursor?: number | null;
        };
        CursorResponse_SearchResult_SongListing: {
            items: {
                item: {
                    artists: components["schemas"]["CreditedArtist"][];
                    cover_art_url?: string | null;
                    /** Format: int32 */
                    id: number;
                    releases: components["schemas"]["ReleaseRef"][];
                    title: string;
                };
                matched_name?: string | null;
            }[];
            /** Format: int32 */
            next_cursor?: number | null;
        };
        CursorResponse_SearchResult_TagListItem: {
            items: {
                item: {
                    /** Format: int32 */
                    id: number;
                    name: string;
                    parents: components["schemas"]["TagRef"][];
                    short_description: string;
                    type: components["schemas"]["TagType"];
                };
                matched_name?: string | null;
            }[];
            /** Format: int32 */
            next_cursor?: number | null;
        };
        CursorResponse_TagAggregate: {
            items: {
                /** Format: int64 */
                count: number;
                /** Format: int32 */
                id: number;
                name: string;
                /** Format: double */
                relevance: number;
                short_description: string;
                /** Format: int32 */
                user_vote?: number | null;
                votes?: components["schemas"]["TagAggregateVote"][];
            }[];
            /** Format: int32 */
            next_cursor?: number | null;
        };
        CursorResponse_UserImageQueueItem: {
            items: {
                /** Format: date-time */
                created_at: string;
                /** Format: date-time */
                handled_at?: string | null;
                handled_by?: null | components["schemas"]["UserSummary"];
                /** Format: int32 */
                id: number;
                /** Format: int32 */
                image_id?: number | null;
                image_url?: string | null;
                status: components["schemas"]["ImageQueueStatus"];
                target?: null | components["schemas"]["ImageQueueListTarget"];
            }[];
            /** Format: int32 */
            next_cursor?: number | null;
        };
        Data_CorrectionDiff: {
            data: {
                /** Format: int32 */
                base_correction_id?: number | null;
                /** Format: int64 */
                base_submission_id?: number | null;
                changes: components["schemas"]["CorrectionDiffEntry"][];
                /** Format: int32 */
                entity_id: number;
                entity_type: components["schemas"]["EntityType"];
                /** Format: int32 */
                target_correction_id: number;
                /** Format: int64 */
                target_submission_id: number;
            };
            /** @enum {string} */
            status: "Ok";
        };
        Data_CorrectionEditData: {
            data: components["schemas"]["CorrectionEditMode"] & {
                baseline_snapshot: {
                    [key: string]: unknown;
                };
                references: components["schemas"]["CorrectionEditReferences"];
            };
            /** @enum {string} */
            status: "Ok";
        };
        Data_CorrectionSubmitResult: {
            data: {
                /** Format: int32 */
                correction_id: number;
                /** Format: int32 */
                entity_id: number;
            };
            /** @enum {string} */
            status: "Ok";
        };
        Data_i32: {
            /** Format: int32 */
            data: number;
            /** @enum {string} */
            status: "Ok";
        };
        Data_Option_CurrentImageMetadata: {
            data: null | {
                /** Format: date-time */
                uploaded_at: string;
                uploaded_by: components["schemas"]["UserSummary"];
            };
            /** @enum {string} */
            status: "Ok";
        };
        Data_RatingSummary: {
            data: {
                /** Format: double */
                average?: number | null;
                /** Format: int64 */
                count: number;
                user_rating?: null | components["schemas"]["Rating"];
            };
            /** @enum {string} */
            status: "Ok";
        };
        Data_Vec_CorrectionDiffEntry: {
            data: {
                after?: unknown;
                before?: unknown;
                path: string;
            }[];
            /** @enum {string} */
            status: "Ok";
        };
        Data_Vec_CorrectionHistoryItem: {
            data: {
                author: components["schemas"]["UserSummary"];
                /** Format: date-time */
                created_at: string;
                description: string;
                /** Format: date-time */
                handled_at?: string | null;
                /** Format: int32 */
                id: number;
                type: components["schemas"]["CorrectionType"];
            }[];
            /** @enum {string} */
            status: "Ok";
        };
        Data_Vec_CorrectionSubmissionSummary: {
            data: {
                author: components["schemas"]["UserSummary"];
                description: string;
                /** Format: int64 */
                submission_id: number;
                /** Format: date-time */
                submitted_at: string;
            }[];
            /** @enum {string} */
            status: "Ok";
        };
        DataArtistCredits: {
            data: components["schemas"]["ArtistCredits"];
            status: string;
        };
        DataComment: {
            data: components["schemas"]["Comment"];
            status: string;
        };
        DataCommentPage: {
            data: components["schemas"]["CommentPage"];
            status: string;
        };
        DataCorrectionDetail: {
            data: components["schemas"]["CorrectionDetail"];
            status: string;
        };
        DataForgotPasswordResponse: {
            data: components["schemas"]["ForgotPasswordResponse"];
            status: string;
        };
        DataHome: {
            data: components["schemas"]["Home"];
            status: string;
        };
        DataImageQueueDetail: {
            data: components["schemas"]["ImageQueueDetail"];
            status: string;
        };
        DataInitDiscography: {
            data: components["schemas"]["InitDiscography"];
            status: string;
        };
        DataNotificationPage: {
            data: components["schemas"]["NotificationPage"];
            status: string;
        };
        DataOptionArtist: {
            data: null | components["schemas"]["Artist"];
            status: string;
        };
        DataOptionCreditRole: {
            data: null | components["schemas"]["CreditRole"];
            status: string;
        };
        DataOptionEvent: {
            data: null | components["schemas"]["Event"];
            status: string;
        };
        DataOptionLabel: {
            data: null | components["schemas"]["Label"];
            status: string;
        };
        DataOptionReleaseDetail: {
            data: null | components["schemas"]["ReleaseDetail"];
            status: string;
        };
        DataOptionSong: {
            data: null | components["schemas"]["Song"];
            status: string;
        };
        DataOptionSongDetail: {
            data: null | components["schemas"]["SongDetail"];
            status: string;
        };
        DataOptionSongLyrics: {
            data: null | components["schemas"]["SongLyrics"];
            status: string;
        };
        DataOptionTag: {
            data: null | components["schemas"]["Tag"];
            status: string;
        };
        DataPageArtist: {
            data: components["schemas"]["PageResponse_ArtistListItem"];
            status: string;
        };
        DataPageEvent: {
            data: components["schemas"]["PageResponse_EventListItem"];
            status: string;
        };
        DataPageFollowedUserCollection: {
            data: components["schemas"]["PageResponse_FollowedUserCollection"];
            status: string;
        };
        DataPageLabel: {
            data: components["schemas"]["PageResponse_LabelListItem"];
            status: string;
        };
        DataPageRelease: {
            data: components["schemas"]["PageResponse_ReleaseListItem"];
            status: string;
        };
        DataPageSong: {
            data: components["schemas"]["PageResponse_SongListing"];
            status: string;
        };
        DataPageTag: {
            data: components["schemas"]["PageResponse_TagListItem"];
            status: string;
        };
        DataPageUserCollection: {
            data: components["schemas"]["PageResponse_UserCollection"];
            status: string;
        };
        DataPageUserCollectionItemDetail: {
            data: components["schemas"]["PageResponse_UserCollectionItemDetail"];
            status: string;
        };
        DataPageUserSummary: {
            data: components["schemas"]["PageResponse_UserSummary"];
            status: string;
        };
        DataPaginatedAppearance: {
            data: components["schemas"]["CursorResponse_Discography"];
            status: string;
        };
        DataPaginatedDiscography: {
            data: components["schemas"]["CursorResponse_Discography"];
            status: string;
        };
        DataPaginatedPendingImageQueueItem: {
            data: components["schemas"]["CursorResponse_PendingImageQueueItem"];
            status: string;
        };
        DataPaginatedTagAggregate: {
            data: components["schemas"]["CursorResponse_TagAggregate"];
            status: string;
        };
        DataPaginatedUserImageQueueItem: {
            data: components["schemas"]["CursorResponse_UserImageQueueItem"];
            status: string;
        };
        DataPendingImageQueueCount: {
            /** Format: int64 */
            data: number;
            status: string;
        };
        DataResendVerificationEmailResponse: {
            data: components["schemas"]["ResendVerificationEmailResponse"];
            status: string;
        };
        DataSearchArtistPage: {
            data: components["schemas"]["CursorResponse_SearchResult_ArtistListItem"];
            status: string;
        };
        DataSearchEventPage: {
            data: components["schemas"]["CursorResponse_SearchResult_EventListItem"];
            status: string;
        };
        DataSearchLabelPage: {
            data: components["schemas"]["CursorResponse_SearchResult_LabelListItem"];
            status: string;
        };
        DataSearchReleasePage: {
            data: components["schemas"]["CursorResponse_SearchResult_ReleaseListItem"];
            status: string;
        };
        DataSearchResponse: {
            data: components["schemas"]["SearchResponse"];
            status: string;
        };
        DataSearchSongPage: {
            data: components["schemas"]["CursorResponse_SearchResult_SongListing"];
            status: string;
        };
        DataSearchTagPage: {
            data: components["schemas"]["CursorResponse_SearchResult_TagListItem"];
            status: string;
        };
        DataSignUpResponse: {
            data: components["schemas"]["SignUpResponse"];
            status: string;
        };
        DataSubscriptionStatus: {
            data: components["schemas"]["SubscriptionStatus"];
            status: string;
        };
        DataTagEntitiesPage: {
            data: components["schemas"]["TagEntitiesPage"];
            status: string;
        };
        DataUnreadCount: {
            data: components["schemas"]["UnreadCount"];
            status: string;
        };
        DataUserCollection: {
            data: components["schemas"]["UserCollection"];
            status: string;
        };
        DataUserCollectionItem: {
            data: components["schemas"]["UserCollectionItem"];
            status: string;
        };
        DataUserProfile: {
            data: components["schemas"]["UserProfile"];
            status: string;
        };
        DataUserRoles: {
            data: components["schemas"]["UserRole"][];
            status: string;
        };
        DataVecArtist: {
            data: components["schemas"]["Artist"][];
            status: string;
        };
        DataVecCreditRoleSummary: {
            data: components["schemas"]["CreditRoleSummary"][];
            status: string;
        };
        DataVecEditableUserRole: {
            data: components["schemas"]["EditableUserRole"][];
            status: string;
        };
        DataVecEvent: {
            data: components["schemas"]["Event"][];
            status: string;
        };
        DataVecLabel: {
            data: components["schemas"]["Label"][];
            status: string;
        };
        DataVecLanguage: {
            data: components["schemas"]["Language"][];
            status: string;
        };
        DataVecRelease: {
            data: components["schemas"]["Release"][];
            status: string;
        };
        DataVecSong: {
            data: components["schemas"]["Song"][];
            status: string;
        };
        DataVecSongLyrics: {
            data: components["schemas"]["SongLyrics"][];
            status: string;
        };
        DataVecTag: {
            data: components["schemas"]["Tag"][];
            status: string;
        };
        DataVecUserRole: {
            data: components["schemas"]["UserRoleEnum"][];
            status: string;
        };
        DataVerifyResetCodeResponse: {
            data: components["schemas"]["VerifyResetCodeResponse"];
            status: string;
        };
        /** @enum {string} */
        DatePrecision: "Day" | "Month" | "Year";
        DateRange: {
            end?: null | components["schemas"]["DateWithPrecision"];
            start?: null | components["schemas"]["DateWithPrecision"];
        };
        DateWithPrecision: {
            precision: components["schemas"]["DatePrecision"];
            /** Format: date */
            value: string;
        };
        DeleteVoteBody: {
            /** Format: int32 */
            tag_id: number;
        };
        Disc: {
            /** Format: int32 */
            index: number;
            name?: string | null;
        };
        DiscInput: {
            /**
             * Format: int32
             * @description The ID of an existing disc on this release, or `None` for a new disc.
             */
            id?: number | null;
            name?: string | null;
        };
        Discography: {
            artist: components["schemas"]["CreditedArtist"][];
            cover_url?: string | null;
            release_date?: null | components["schemas"]["DateWithPrecision"];
            /** Format: int32 */
            release_id: number;
            release_type: components["schemas"]["ReleaseType"];
            title: string;
        };
        /** @enum {string} */
        EditableUserRole: "Moderator";
        EditReference_Language: ({
            code: string;
            /** Format: int32 */
            id: number;
            name: string;
        } & {
            /** @enum {string} */
            kind: "Resolved";
        }) | {
            /** Format: int32 */
            id: number;
            /** @enum {string} */
            kind: "Unresolved";
        };
        EditReference_NamedReference: ({
            /** Format: int32 */
            id: number;
            name: string;
        } & {
            /** @enum {string} */
            kind: "Resolved";
        }) | {
            /** Format: int32 */
            id: number;
            /** @enum {string} */
            kind: "Unresolved";
        };
        EditReference_SongRef: ({
            /** Format: int32 */
            id: number;
            title: string;
        } & {
            /** @enum {string} */
            kind: "Resolved";
        }) | {
            /** Format: int32 */
            id: number;
            /** @enum {string} */
            kind: "Unresolved";
        };
        /** @enum {string} */
        EntityCommentTarget: "artist" | "release" | "song" | "label" | "event" | "correction" | "image-queue";
        /** @description Nonblank name or title of at most 128 UTF-16 code units. */
        EntityIdent: string;
        EntityMeta: {
            /** Format: int32 */
            id: number;
            kind: components["schemas"]["NotificationEntityKind"];
            name: string;
        };
        /** @description Discriminated union of entity summaries, tagged by `entity_type`. */
        EntitySummary: (components["schemas"]["ArtistSummary"] & {
            /** @enum {string} */
            entity_type: "Artist";
        }) | (components["schemas"]["ReleaseSummary"] & {
            /** @enum {string} */
            entity_type: "Release";
        }) | (components["schemas"]["SongSummary"] & {
            /** @enum {string} */
            entity_type: "Song";
        }) | (components["schemas"]["TagSummary"] & {
            /** @enum {string} */
            entity_type: "Tag";
        }) | (components["schemas"]["EventSummary"] & {
            /** @enum {string} */
            entity_type: "Event";
        }) | (components["schemas"]["LabelSummary"] & {
            /** @enum {string} */
            entity_type: "Label";
        });
        /** @enum {string} */
        EntityType: "Artist" | "Label" | "Release" | "Song" | "Tag" | "Event" | "SongLyrics" | "CreditRole";
        /** @enum {string} */
        EntityUserCollectionSort: "collected_at" | "follower_count";
        /** @enum {string} */
        EntityUserCollectionTarget: "artist" | "label" | "release" | "song" | "tag" | "event";
        Error: {
            message: string;
            /** @enum {string} */
            status: "Err";
        };
        Event: {
            alternative_names?: components["schemas"]["AlternativeName"][];
            description?: string;
            end_date?: null | components["schemas"]["DateWithPrecision"];
            /** Format: int32 */
            id: number;
            links?: string[];
            location?: components["schemas"]["Location"];
            name: string;
            short_description?: string;
            start_date?: null | components["schemas"]["DateWithPrecision"];
        };
        EventDates: {
            end?: null | components["schemas"]["DateWithPrecision"];
            start: components["schemas"]["DateWithPrecision"];
        };
        EventListItem: {
            end_date?: null | components["schemas"]["DateWithPrecision"];
            /** Format: int32 */
            id: number;
            location: components["schemas"]["Location"];
            name: string;
            short_description: string;
            start_date?: null | components["schemas"]["DateWithPrecision"];
        };
        EventSummary: {
            /** Format: int32 */
            id: number;
            name: string;
            start_date?: null | components["schemas"]["DateWithPrecision"];
        };
        ForgotPasswordRequest: {
            email: string;
        };
        ForgotPasswordResponse: {
            /** Format: int64 */
            resend_cooldown_seconds: number;
            /** Format: int64 */
            verification_code_expires_minutes: number;
        };
        Home: {
            popular: components["schemas"]["PopularItems"];
            statistics: components["schemas"]["HomeStatistics"];
        };
        HomeStatistics: {
            /** Format: int64 */
            artists: number;
            /** Format: int64 */
            releases: number;
            /** Format: int64 */
            songs: number;
            /** Format: int64 */
            tags: number;
        };
        /**
         * Format: uri
         * @description An HTTP or HTTPS URL.
         */
        HttpUrl: string;
        /** @enum {string} */
        ImageQueueAction: "Approve" | "Reject";
        ImageQueueDetail: {
            /** Format: date-time */
            created_at: string;
            created_by: components["schemas"]["UserSummary"];
            description?: string | null;
            /** Format: date-time */
            handled_at?: string | null;
            handled_by?: null | components["schemas"]["UserSummary"];
            /** Format: int32 */
            id: number;
            image?: null | components["schemas"]["ImageSummary"];
            /** Format: int32 */
            image_id?: number | null;
            is_subscribed: boolean;
            /** Format: int32 */
            next_id?: number | null;
            /** Format: int32 */
            previous_id?: number | null;
            status: components["schemas"]["ImageQueueStatus"];
            target: components["schemas"]["ImageQueueTarget"];
        };
        ImageQueueListTarget: {
            name: string;
            type: components["schemas"]["ImageQueueType"];
        };
        /** @enum {string} */
        ImageQueueModerationAction: "Approved" | "Rejected";
        /** @enum {string} */
        ImageQueueStatus: "Pending" | "Approved" | "Rejected" | "Cancelled";
        ImageQueueTarget: {
            current_image_url: string | null;
            /** Format: int32 */
            id: number;
            /** @enum {string} */
            kind: "artist";
            name: string;
        } | {
            current_image_url: string | null;
            /** Format: int32 */
            id: number;
            /** @enum {string} */
            kind: "release";
            name: string;
        };
        /** @enum {string} */
        ImageQueueType: "artist" | "release";
        ImageSummary: {
            /** Format: int32 */
            id: number;
            /** Format: date-time */
            uploaded_at: string;
            uploaded_by: components["schemas"]["UserSummary"];
            url: string;
        };
        InitDiscography: {
            album: components["schemas"]["CursorResponse_Discography"];
            compilation: components["schemas"]["CursorResponse_Discography"];
            demo: components["schemas"]["CursorResponse_Discography"];
            ep: components["schemas"]["CursorResponse_Discography"];
            other: components["schemas"]["CursorResponse_Discography"];
            single: components["schemas"]["CursorResponse_Discography"];
        };
        InvalidMembershipReference: {
            /** Format: int32 */
            artist_id: number;
            /** @enum {string} */
            reason: "Missing";
        } | {
            actual: components["schemas"]["ArtistType"];
            /** Format: int32 */
            artist_id: number;
            expected: components["schemas"]["ArtistType"];
            /** @enum {string} */
            reason: "TypeMismatch";
        };
        InvalidReference: {
            entity_type: components["schemas"]["ReferenceType"];
            /** Format: int32 */
            id: number;
        };
        Label: {
            dissolved_date?: null | components["schemas"]["DateWithPrecision"];
            founded_date?: null | components["schemas"]["DateWithPrecision"];
            founders: components["schemas"]["SimpleArtist"][];
            /** Format: int32 */
            id: number;
            links: string[];
            localized_names: components["schemas"]["LocalizedName"][];
            name: string;
            search_terms: string[];
        };
        LabelListItem: {
            founded_date?: null | components["schemas"]["DateWithPrecision"];
            founders: components["schemas"]["SimpleArtist"][];
            /** Format: int32 */
            id: number;
            localized_names: components["schemas"]["LocalizedName"][];
            name: string;
        };
        LabelSummary: {
            /** Format: int32 */
            id: number;
            name: string;
        };
        Language: {
            code: string;
            /** Format: int32 */
            id: number;
            name: string;
        };
        Links: components["schemas"]["HttpUrl"][];
        LocalizedName: {
            language: components["schemas"]["Language"];
            name: string;
        };
        LocalizedTitle: {
            language: components["schemas"]["Language"];
            title: string;
        };
        Location: {
            city?: null | components["schemas"]["NonBlankString"];
            country?: null | components["schemas"]["NonBlankString"];
            province?: null | components["schemas"]["NonBlankString"];
        };
        MarkReadRequest: {
            through_seq: string;
        };
        MarkUnreadRequest: {
            from_seq: string;
        };
        Membership: {
            artist: components["schemas"]["SimpleArtist"];
            roles?: components["schemas"]["CreditRoleRef"][];
            tenure?: components["schemas"]["Tenure"][];
        };
        MergedArtist: {
            aliases?: number[];
            artist_type?: components["schemas"]["ArtistType"];
            current_location?: null | components["schemas"]["Location"];
            dates?: null | components["schemas"]["DateRange"];
            links?: string[];
            localized_names?: components["schemas"]["RawLocalizedName"][];
            memberships?: components["schemas"]["NewMembership"][];
            name?: string;
            start_location?: null | components["schemas"]["Location"];
            text_aliases?: string[];
        };
        MergedCreditRole: {
            description?: string;
            inherits?: number[];
            name?: string;
            short_description?: string;
        };
        MergedEvent: {
            alternative_names?: string[];
            dates?: null | components["schemas"]["EventDates"];
            description?: string;
            links?: string[];
            location?: null | components["schemas"]["Location"];
            name?: string;
            short_description?: string;
        };
        MergedLabel: {
            dates?: null | components["schemas"]["DateRange"];
            founders?: number[];
            links?: string[];
            localized_names?: components["schemas"]["RawLocalizedName"][];
            name?: string;
            search_terms?: string[];
        };
        MergedRelease: {
            artists?: components["schemas"]["RawArtistCredit"][];
            catalog_numbers?: components["schemas"]["CatalogNumberInput"][];
            credits?: components["schemas"]["CreditInput"][];
            discs?: components["schemas"]["DiscInput"][];
            links?: string[];
            localized_titles?: components["schemas"]["RawLocalizedTitle"][];
            recording_period?: null | components["schemas"]["DateRange"];
            release_date?: null | components["schemas"]["DateWithPrecision"];
            release_events?: number[];
            release_type?: components["schemas"]["ReleaseType"];
            search_terms?: string[];
            title?: string;
            tracks?: components["schemas"]["Track"][];
        };
        MergedSong: {
            artists?: components["schemas"]["RawArtistCredit"][];
            credits?: components["schemas"]["NewSongCredit"][];
            languages?: number[];
            links?: string[];
            localized_titles?: components["schemas"]["RawLocalizedName"][];
            relations?: components["schemas"]["NewSongRelation"][];
            search_terms?: string[];
            title?: string;
        };
        MergedSongLyrics: {
            content?: string;
            is_main?: boolean;
        };
        MergedTag: {
            alternative_names?: string[];
            description?: string;
            name?: string;
            relations?: components["schemas"]["NewTagRelation"][];
            short_description?: string;
            type?: components["schemas"]["TagType"];
        };
        Message: {
            message: string;
            /** @enum {string} */
            status: "Ok";
        };
        NewArtist: {
            /** @description List of id of artist aliases */
            aliases?: number[] | null;
            artist_type: components["schemas"]["ArtistType"];
            current_location?: null | components["schemas"]["Location"];
            dates?: null | components["schemas"]["DateRange"];
            links?: null | components["schemas"]["Links"];
            localized_names?: components["schemas"]["NewLocalizedName"][] | null;
            /** @description The groups an individual belongs to or the members of a group. */
            memberships?: components["schemas"]["NewMembership"][] | null;
            name: components["schemas"]["EntityIdent"];
            start_location?: null | components["schemas"]["Location"];
            /** @description Aliases without own page */
            text_aliases?: components["schemas"]["EntityIdent"][] | null;
        };
        NewCorrection_NewArtist: {
            data: {
                /** @description List of id of artist aliases */
                aliases?: number[] | null;
                artist_type: components["schemas"]["ArtistType"];
                current_location?: null | components["schemas"]["Location"];
                dates?: null | components["schemas"]["DateRange"];
                links?: null | components["schemas"]["Links"];
                localized_names?: components["schemas"]["NewLocalizedName"][] | null;
                /** @description The groups an individual belongs to or the members of a group. */
                memberships?: components["schemas"]["NewMembership"][] | null;
                name: components["schemas"]["EntityIdent"];
                start_location?: null | components["schemas"]["Location"];
                /** @description Aliases without own page */
                text_aliases?: components["schemas"]["EntityIdent"][] | null;
            };
            description: string;
        };
        NewCorrection_NewCreditRole: {
            data: {
                description?: string | null;
                name: components["schemas"]["EntityIdent"];
                short_description?: string | null;
                super_roles?: number[] | null;
            };
            description: string;
        };
        NewCorrection_NewEvent: {
            data: {
                alternative_names?: components["schemas"]["EntityIdent"][] | null;
                dates?: null | components["schemas"]["EventDates"];
                description?: string | null;
                links?: null | components["schemas"]["Links"];
                location?: null | components["schemas"]["Location"];
                name: components["schemas"]["EntityIdent"];
                short_description?: string | null;
            };
            description: string;
        };
        NewCorrection_NewLabel: {
            data: {
                dates?: null | components["schemas"]["DateRange"];
                founders?: number[] | null;
                links?: null | components["schemas"]["Links"];
                localized_names?: components["schemas"]["NewLocalizedName"][] | null;
                name: components["schemas"]["EntityIdent"];
                search_terms?: string[] | null;
            };
            description: string;
        };
        NewCorrection_NewRelease: {
            data: {
                artists: components["schemas"]["ArtistCredit"][];
                catalog_numbers: components["schemas"]["CatalogNumberInput"][];
                credits: components["schemas"]["CreditInput"][];
                discs: components["schemas"]["DiscInput"][];
                links: components["schemas"]["Links"];
                localized_titles: components["schemas"]["NewLocalizedTitle"][];
                recording_period?: null | components["schemas"]["DateRange"];
                release_date?: null | components["schemas"]["DateWithPrecision"];
                release_events: number[];
                release_type: components["schemas"]["ReleaseType"];
                search_terms?: string[] | null;
                title: components["schemas"]["EntityIdent"];
                tracks: components["schemas"]["TrackInput"][];
            };
            description: string;
        };
        NewCorrection_NewSong: {
            data: {
                artists?: components["schemas"]["ArtistCredit"][] | null;
                credits?: components["schemas"]["NewSongCredit"][] | null;
                languages?: number[] | null;
                links?: null | components["schemas"]["Links"];
                localized_titles?: components["schemas"]["NewLocalizedName"][] | null;
                relations?: components["schemas"]["NewSongRelation"][] | null;
                search_terms?: string[] | null;
                title: components["schemas"]["EntityIdent"];
            };
            description: string;
        };
        NewCorrection_NewSongLyrics: {
            data: {
                content: string;
                is_main: boolean;
                /** Format: int32 */
                language_id: number;
                /** Format: int32 */
                song_id: number;
            };
            description: string;
        };
        NewCorrection_NewTag: {
            data: {
                alternative_names?: components["schemas"]["EntityIdent"][] | null;
                description?: string | null;
                name: components["schemas"]["EntityIdent"];
                relations?: components["schemas"]["NewTagRelation"][] | null;
                short_description?: string | null;
                type: components["schemas"]["TagType"];
            };
            description: string;
        };
        NewCreditRole: {
            description?: string | null;
            name: components["schemas"]["EntityIdent"];
            short_description?: string | null;
            super_roles?: number[] | null;
        };
        NewEvent: {
            alternative_names?: components["schemas"]["EntityIdent"][] | null;
            dates?: null | components["schemas"]["EventDates"];
            description?: string | null;
            links?: null | components["schemas"]["Links"];
            location?: null | components["schemas"]["Location"];
            name: components["schemas"]["EntityIdent"];
            short_description?: string | null;
        };
        NewLabel: {
            dates?: null | components["schemas"]["DateRange"];
            founders?: number[] | null;
            links?: null | components["schemas"]["Links"];
            localized_names?: components["schemas"]["NewLocalizedName"][] | null;
            name: components["schemas"]["EntityIdent"];
            search_terms?: string[] | null;
        };
        NewLocalizedName: {
            /** Format: int32 */
            language_id: number;
            name: components["schemas"]["EntityIdent"];
        };
        NewLocalizedTitle: {
            /** Format: int32 */
            language_id: number;
            title: components["schemas"]["EntityIdent"];
        };
        NewMembership: {
            /** Format: int32 */
            artist_id: number;
            roles: number[];
            tenure: components["schemas"]["Tenure"][];
        };
        NewRelease: {
            artists: components["schemas"]["ArtistCredit"][];
            catalog_numbers: components["schemas"]["CatalogNumberInput"][];
            credits: components["schemas"]["CreditInput"][];
            discs: components["schemas"]["DiscInput"][];
            links: components["schemas"]["Links"];
            localized_titles: components["schemas"]["NewLocalizedTitle"][];
            recording_period?: null | components["schemas"]["DateRange"];
            release_date?: null | components["schemas"]["DateWithPrecision"];
            release_events: number[];
            release_type: components["schemas"]["ReleaseType"];
            search_terms?: string[] | null;
            title: components["schemas"]["EntityIdent"];
            tracks: components["schemas"]["TrackInput"][];
        };
        NewSong: {
            artists?: components["schemas"]["ArtistCredit"][] | null;
            credits?: components["schemas"]["NewSongCredit"][] | null;
            languages?: number[] | null;
            links?: null | components["schemas"]["Links"];
            localized_titles?: components["schemas"]["NewLocalizedName"][] | null;
            relations?: components["schemas"]["NewSongRelation"][] | null;
            search_terms?: string[] | null;
            title: components["schemas"]["EntityIdent"];
        };
        NewSongCredit: {
            /** Format: int32 */
            artist_id: number;
            /** Format: int32 */
            role_id?: number | null;
        };
        NewSongLyrics: {
            content: string;
            is_main: boolean;
            /** Format: int32 */
            language_id: number;
            /** Format: int32 */
            song_id: number;
        };
        NewSongLyricsEdit: {
            content: string;
            is_main: boolean;
        };
        NewSongRelation: {
            description: string;
            direction: components["schemas"]["SongRelationDirection"];
            /** Format: int32 */
            related_song_id: number;
            relation_type: components["schemas"]["SongRelationType"];
        };
        NewTag: {
            alternative_names?: components["schemas"]["EntityIdent"][] | null;
            description?: string | null;
            name: components["schemas"]["EntityIdent"];
            relations?: components["schemas"]["NewTagRelation"][] | null;
            short_description?: string | null;
            type: components["schemas"]["TagType"];
        };
        NewTagRelation: {
            /** Format: int32 */
            related_tag_id: number;
            type: components["schemas"]["TagRelationType"];
        };
        /** @description Text containing at least one non-whitespace character. */
        NonBlankString: string;
        NonEmptyString: string;
        NotificationBody: {
            actor: components["schemas"]["UserSummary"];
            correction: components["schemas"]["EntityMeta"];
            /** @enum {string} */
            kind: "CorrectionReviewRequested";
        } | {
            actor: components["schemas"]["UserSummary"];
            correction: components["schemas"]["EntityMeta"];
            /** @enum {string} */
            kind: "CorrectionUpdated";
        } | {
            action: components["schemas"]["CorrectionModerationAction"];
            actor: components["schemas"]["UserSummary"];
            correction: components["schemas"]["EntityMeta"];
            /** @enum {string} */
            kind: "CorrectionModerated";
        } | {
            /** Format: int32 */
            additional_commenter_count: number;
            commenters: [
            ] | [
                components["schemas"]["UserSummary"]
            ] | [
                components["schemas"]["UserSummary"],
                components["schemas"]["UserSummary"]
            ];
            container?: null | components["schemas"]["EntityMeta"];
            /** @enum {string} */
            kind: "CommentThreadUpdated";
            latest: components["schemas"]["CommentPreview"];
        } | {
            container?: null | components["schemas"]["EntityMeta"];
            /** @enum {string} */
            kind: "CommentReplied";
            reply: components["schemas"]["CommentPreview"];
        } | {
            actor: components["schemas"]["UserSummary"];
            /** @enum {string} */
            kind: "UserFollowed";
        } | {
            actor: components["schemas"]["UserSummary"];
            collection: components["schemas"]["CollectionReference"];
            /** @enum {string} */
            kind: "CollectionFollowed";
        } | {
            actor: components["schemas"]["UserSummary"];
            collection: components["schemas"]["CollectionReference"];
            /** @enum {string} */
            kind: "CollectionItemAdded";
        } | {
            action: components["schemas"]["ImageQueueModerationAction"];
            actor: components["schemas"]["UserSummary"];
            image_queue: components["schemas"]["EntityMeta"];
            image_type: components["schemas"]["NotificationImageType"];
            /** @enum {string} */
            kind: "ImageQueueModerated";
        } | {
            actor: components["schemas"]["UserSummary"];
            /** @enum {string} */
            kind: "AccountRoleChanged";
            new_roles: string[];
        };
        /**
         * @description Category for frontend filtering of notifications.
         * @enum {string}
         */
        NotificationCategory: "Correction" | "Comment" | "Social" | "Collection" | "ImageQueue" | "Account";
        NotificationCursor: {
            before_inbox_seq: string;
            snapshot_inbox_seq: string;
        };
        /** @enum {string} */
        NotificationEntityKind: "Artist" | "Release" | "Song" | "Label" | "Event" | "Tag" | "Correction" | "ImageQueue";
        /** @enum {string} */
        NotificationImageType: "Profile" | "Cover";
        NotificationItem: {
            body: components["schemas"]["NotificationBody"];
            /** Format: date-time */
            created_at: string;
            id: string;
            is_unread: boolean;
            /** Format: date-time */
            last_activity_at: string;
            /** Format: date-time */
            saved_at?: string | null;
            through_seq: string;
        };
        NotificationPage: {
            items: components["schemas"]["NotificationItem"][];
            next_cursor?: null | components["schemas"]["NotificationCursor"];
            snapshot_inbox_seq: string;
        };
        /** @enum {string} */
        NotificationState: "inbox" | "unread" | "saved";
        PageResponse_ArtistListItem: {
            items: {
                artist_type: components["schemas"]["ArtistType"];
                current_location: components["schemas"]["Location"];
                /** Format: int32 */
                id: number;
                name: string;
                profile_image_url?: string | null;
            }[];
            /** Format: int64 */
            page: number;
            /** Format: int32 */
            page_size: number;
            /** Format: int64 */
            total_items: number;
            /** Format: int64 */
            total_pages: number;
        };
        PageResponse_EventListItem: {
            items: {
                end_date?: null | components["schemas"]["DateWithPrecision"];
                /** Format: int32 */
                id: number;
                location: components["schemas"]["Location"];
                name: string;
                short_description: string;
                start_date?: null | components["schemas"]["DateWithPrecision"];
            }[];
            /** Format: int64 */
            page: number;
            /** Format: int32 */
            page_size: number;
            /** Format: int64 */
            total_items: number;
            /** Format: int64 */
            total_pages: number;
        };
        PageResponse_FollowedUserCollection: {
            items: {
                collection: components["schemas"]["UserCollection"];
                /** Format: date-time */
                followed_at: string;
            }[];
            /** Format: int64 */
            page: number;
            /** Format: int32 */
            page_size: number;
            /** Format: int64 */
            total_items: number;
            /** Format: int64 */
            total_pages: number;
        };
        PageResponse_LabelListItem: {
            items: {
                founded_date?: null | components["schemas"]["DateWithPrecision"];
                founders: components["schemas"]["SimpleArtist"][];
                /** Format: int32 */
                id: number;
                localized_names: components["schemas"]["LocalizedName"][];
                name: string;
            }[];
            /** Format: int64 */
            page: number;
            /** Format: int32 */
            page_size: number;
            /** Format: int64 */
            total_items: number;
            /** Format: int64 */
            total_pages: number;
        };
        PageResponse_ReleaseListItem: {
            items: {
                artists: components["schemas"]["CreditedArtist"][];
                catalog_numbers: string[];
                cover_art_url?: string | null;
                /** Format: int32 */
                id: number;
                release_date?: null | components["schemas"]["DateWithPrecision"];
                release_type: components["schemas"]["ReleaseType"];
                title: string;
            }[];
            /** Format: int64 */
            page: number;
            /** Format: int32 */
            page_size: number;
            /** Format: int64 */
            total_items: number;
            /** Format: int64 */
            total_pages: number;
        };
        PageResponse_SongListing: {
            items: {
                artists: components["schemas"]["CreditedArtist"][];
                cover_art_url?: string | null;
                /** Format: int32 */
                id: number;
                releases: components["schemas"]["ReleaseRef"][];
                title: string;
            }[];
            /** Format: int64 */
            page: number;
            /** Format: int32 */
            page_size: number;
            /** Format: int64 */
            total_items: number;
            /** Format: int64 */
            total_pages: number;
        };
        PageResponse_TagListItem: {
            items: {
                /** Format: int32 */
                id: number;
                name: string;
                parents: components["schemas"]["TagRef"][];
                short_description: string;
                type: components["schemas"]["TagType"];
            }[];
            /** Format: int64 */
            page: number;
            /** Format: int32 */
            page_size: number;
            /** Format: int64 */
            total_items: number;
            /** Format: int64 */
            total_pages: number;
        };
        PageResponse_UserCollection: {
            items: {
                description: string;
                /** Format: date-time */
                followed_at?: string | null;
                /** Format: int64 */
                follower_count: number;
                /** Format: int32 */
                id: number;
                is_following?: boolean | null;
                is_public: boolean;
                /** Format: int64 */
                item_count: number;
                name: string;
                owner: components["schemas"]["UserCollectionOwner"];
            }[];
            /** Format: int64 */
            page: number;
            /** Format: int32 */
            page_size: number;
            /** Format: int64 */
            total_items: number;
            /** Format: int64 */
            total_pages: number;
        };
        PageResponse_UserCollectionItemDetail: {
            items: {
                description?: string | null;
                entity?: null | components["schemas"]["EntitySummary"];
                /** Format: int32 */
                entity_id?: number | null;
                entity_type: components["schemas"]["EntityType"];
                /** Format: int32 */
                id: number;
            }[];
            /** Format: int64 */
            page: number;
            /** Format: int32 */
            page_size: number;
            /** Format: int64 */
            total_items: number;
            /** Format: int64 */
            total_pages: number;
        };
        PageResponse_UserSummary: {
            items: {
                /** Format: int32 */
                id: number;
                name: string;
                roles: components["schemas"]["UserRole"][];
            }[];
            /** Format: int64 */
            page: number;
            /** Format: int32 */
            page_size: number;
            /** Format: int64 */
            total_items: number;
            /** Format: int64 */
            total_pages: number;
        };
        PendingReview: {
            issues: components["schemas"]["ReviewIssue"][];
            upstream_changes: components["schemas"]["CorrectionDiffEntry"][];
        };
        /** @enum {string} */
        Permission: "correction.manage" | "comment.manage" | "image.queue.manage" | "admin.user.read" | "admin.user.role.write";
        PopularItems: {
            artists: components["schemas"]["ArtistListItem"][];
            releases: components["schemas"]["ReleaseListItem"][];
        };
        PreviewCorrectionRequest: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            /** Format: int32 */
            correction_id: number;
            data: {
                [key: string]: unknown;
            };
            description: string;
            /** Format: int64 */
            submission_id: number;
        };
        /** @enum {number} */
        Rating: 0.5 | 1 | 1.5 | 2 | 2.5 | 3 | 3.5 | 4 | 4.5 | 5;
        RatingSummary: {
            /** Format: double */
            average?: number | null;
            /** Format: int64 */
            count: number;
            user_rating?: null | components["schemas"]["Rating"];
        };
        RawArtistCredit: {
            /** Format: int32 */
            artist_id: number;
            credit_name?: string | null;
            join_phrase?: string | null;
        };
        RawLocalizedName: {
            /** Format: int32 */
            language_id: number;
            name: string;
        };
        RawLocalizedTitle: {
            /** Format: int32 */
            language_id: number;
            title: string;
        };
        ReadAllRequest: {
            snapshot_inbox_seq: string;
        };
        /** @enum {string} */
        ReferenceType: "Artist" | "CreditRole" | "Label" | "Event" | "Song" | "Tag" | "Language";
        Release: {
            artists?: components["schemas"]["CreditedArtist"][];
            catalog_nums?: components["schemas"]["CatalogNumber"][];
            cover_art_url?: string | null;
            credits?: components["schemas"]["ReleaseCredit"][];
            discs?: components["schemas"]["ReleaseDisc"][];
            events?: components["schemas"]["SimpleEvent"][];
            /** Format: int32 */
            id: number;
            links?: string[];
            localized_titles?: components["schemas"]["LocalizedTitle"][];
            recording_date_end?: null | components["schemas"]["DateWithPrecision"];
            recording_date_start?: null | components["schemas"]["DateWithPrecision"];
            release_date?: null | components["schemas"]["DateWithPrecision"];
            release_type: components["schemas"]["ReleaseType"];
            search_terms?: string[];
            title: string;
            tracks?: components["schemas"]["ReleaseTrack"][];
        };
        ReleaseArtist: {
            /** Format: int32 */
            id: number;
            name: string;
        };
        ReleaseCoverArtFormData: {
            /** Format: binary */
            data: string;
            description: string;
        };
        ReleaseCredit: {
            artist: components["schemas"]["ReleaseArtist"];
            on: [
                number,
                ...number[]
            ] | null;
            role: components["schemas"]["CreditRoleRef"];
        };
        ReleaseDetail: components["schemas"]["Release"] & {
            rating: components["schemas"]["RatingSummary"];
        };
        ReleaseDisc: {
            /** Format: int32 */
            id: number;
            name?: string | null;
        };
        ReleaseListItem: {
            artists: components["schemas"]["CreditedArtist"][];
            catalog_numbers: string[];
            cover_art_url?: string | null;
            /** Format: int32 */
            id: number;
            release_date?: null | components["schemas"]["DateWithPrecision"];
            release_type: components["schemas"]["ReleaseType"];
            title: string;
        };
        ReleaseRef: {
            /** Format: int32 */
            id: number;
            title: string;
        };
        /** @enum {string} */
        ReleaseSortField: "release_date" | "created_at" | "updated_at";
        ReleaseSummary: {
            artists?: components["schemas"]["CreditedArtist"][];
            cover_art_url?: string | null;
            /** Format: int32 */
            id: number;
            release_date?: null | components["schemas"]["DateWithPrecision"];
            release_type: components["schemas"]["ReleaseType"];
            title: string;
        };
        ReleaseTrack: {
            artists?: components["schemas"]["CreditedArtist"][];
            /** Format: int32 */
            disc_id: number;
            display_title?: string | null;
            /**
             * Format: int32
             * @description Milliseconds of this track
             */
            duration?: number | null;
            /** Format: int32 */
            id: number;
            song: components["schemas"]["SongRef"];
            track_number?: string | null;
        };
        ReleaseTrackPosition: {
            /** Format: int32 */
            disc_number: number;
            track_number?: string | null;
        };
        /** @enum {string} */
        ReleaseType: "Album" | "Ep" | "Single" | "Compilation" | "Demo" | "Other";
        ReorderUserCollectionItemsRequest: {
            item_ids: number[];
        };
        ResendVerificationEmailRequest: {
            email: string;
        };
        ResendVerificationEmailResponse: {
            /** Format: int64 */
            resend_cooldown_seconds: number;
            /** Format: int64 */
            verification_code_expires_minutes: number;
        };
        ResetPasswordRequest: {
            password: string;
        };
        ReviewIssue: {
            /** @enum {string} */
            kind: "InvalidReference";
            reference: components["schemas"]["InvalidReference"];
        } | {
            /** @enum {string} */
            kind: "InvalidMembershipReference";
            reference: components["schemas"]["InvalidMembershipReference"];
        };
        /** @enum {string} */
        Score: "Veto" | "Low" | "Medium" | "High";
        SearchResponse: {
            artists: components["schemas"]["CursorResponse_SearchResult_ArtistListItem"];
            events: components["schemas"]["CursorResponse_SearchResult_EventListItem"];
            labels: components["schemas"]["CursorResponse_SearchResult_LabelListItem"];
            releases: components["schemas"]["CursorResponse_SearchResult_ReleaseListItem"];
            songs: components["schemas"]["CursorResponse_SearchResult_SongListing"];
            tags: components["schemas"]["CursorResponse_SearchResult_TagListItem"];
        };
        SetRatingRequest: {
            rating: null | components["schemas"]["Rating"];
        };
        SetUserRolesRequest: {
            roles: components["schemas"]["EditableUserRole"][];
        };
        SignUpRequest: {
            email: string;
            password: string;
            username: string;
        };
        SignUpResponse: {
            /** Format: int64 */
            resend_cooldown_seconds: number;
            /** Format: int64 */
            signup_expires_hours: number;
            /** Format: int64 */
            verification_code_expires_minutes: number;
        };
        SimpleArtist: {
            /** Format: int32 */
            id: number;
            name: string;
        };
        SimpleEvent: {
            /** Format: int32 */
            id: number;
            name: string;
        };
        SimpleLabel: {
            /** Format: int32 */
            id: number;
            name: string;
        };
        Song: {
            artists?: components["schemas"]["CreditedArtist"][];
            credits?: components["schemas"]["SongCredit"][];
            /** Format: int32 */
            id: number;
            languages?: components["schemas"]["Language"][];
            links?: string[];
            localized_titles?: components["schemas"]["LocalizedTitle"][];
            lyrics?: components["schemas"]["SongLyrics"][];
            relations?: components["schemas"]["SongRelation"][];
            releases?: components["schemas"]["SongRelease"][];
            search_terms: string[];
            title: string;
        };
        SongCredit: {
            artist: components["schemas"]["SimpleArtist"];
            role?: null | components["schemas"]["CreditRoleRef"];
        };
        SongDetail: components["schemas"]["Song"] & {
            rating: components["schemas"]["RatingSummary"];
        };
        SongListing: {
            artists: components["schemas"]["CreditedArtist"][];
            cover_art_url?: string | null;
            /** Format: int32 */
            id: number;
            releases: components["schemas"]["ReleaseRef"][];
            title: string;
        };
        SongLyrics: {
            content: string;
            /** Format: int32 */
            id: number;
            is_main: boolean;
            language: components["schemas"]["Language"];
            /** Format: int32 */
            song_id: number;
        };
        SongRef: {
            /** Format: int32 */
            id: number;
            title: string;
        };
        SongRelation: {
            description: string;
            direction: components["schemas"]["SongRelationDirection"];
            song: components["schemas"]["SongRelationSummary"];
            type: components["schemas"]["SongRelationType"];
        };
        /** @enum {string} */
        SongRelationDirection: "Source" | "Derived";
        SongRelationSummary: {
            artists: components["schemas"]["CreditedArtist"][];
            /** Format: int32 */
            id: number;
            release?: null | components["schemas"]["SongRelease"];
            title: string;
        };
        /** @enum {string} */
        SongRelationType: "Derived" | "Arrangement" | "Cover" | "Remix" | "Live" | "Instrumental" | "Medley";
        SongRelease: {
            cover_art_url?: string | null;
            /** Format: int32 */
            id: number;
            release_date?: null | components["schemas"]["DateWithPrecision"];
            title: string;
            track_positions: components["schemas"]["ReleaseTrackPosition"][];
        };
        SongSummary: {
            artists?: components["schemas"]["CreditedArtist"][];
            cover_art_url?: string | null;
            /** Format: int32 */
            id: number;
            title: string;
        };
        /** @enum {string} */
        SortDirection: "asc" | "desc";
        SubmissionConflict: (components["schemas"]["Error"] & {
            /** Format: int32 */
            correction_id: number;
        } & {
            /** @enum {string} */
            kind: "SubmissionChanged";
        }) | (components["schemas"]["Error"] & {
            /** Format: int32 */
            correction_id: number;
            edit: components["schemas"]["CorrectionEditData"];
        } & {
            /** @enum {string} */
            kind: "PublishedChanged";
        });
        SubmissionRef: {
            /** Format: int32 */
            correction_id: number;
            /** Format: int64 */
            submission_id: number;
        };
        SubmissionValidationError: (components["schemas"]["Error"] & {
            /** @enum {string} */
            kind: "EmptyProposal";
        }) | (components["schemas"]["Error"] & {
            /** @enum {string} */
            kind: "DuplicateSubmission";
        }) | (components["schemas"]["Error"] & {
            /** @enum {string} */
            kind: "InvalidInput";
        }) | {
            /** @enum {string} */
            kind: "InvalidReferences";
            references: components["schemas"]["CorrectionEditReferences"];
        };
        SubscriptionStatus: {
            subscribed: boolean;
        };
        Tag: {
            alt_names?: components["schemas"]["AlternativeName"][];
            description: string;
            /** Format: int32 */
            id: number;
            name: string;
            relations?: components["schemas"]["TagRelation"][];
            short_description: string;
            type: components["schemas"]["TagType"];
        };
        TagAggregateVote: {
            /** Format: int32 */
            score: number;
            user_name: string;
        };
        TagEntitiesPage: {
            /** @enum {string} */
            entity_type: "release";
            page: components["schemas"]["PageResponse_ReleaseListItem"];
        } | {
            /** @enum {string} */
            entity_type: "song";
            page: components["schemas"]["PageResponse_SongListing"];
        } | {
            /** @enum {string} */
            entity_type: "artist";
            page: components["schemas"]["PageResponse_ArtistListItem"];
        };
        TagListItem: {
            /** Format: int32 */
            id: number;
            name: string;
            parents: components["schemas"]["TagRef"][];
            short_description: string;
            type: components["schemas"]["TagType"];
        };
        TagRef: {
            /** Format: int32 */
            id: number;
            name: string;
            type: components["schemas"]["TagType"];
        };
        TagRelation: {
            tag: components["schemas"]["TagRef"];
            type: components["schemas"]["TagRelationType"];
        };
        /** @enum {string} */
        TagRelationType: "Inherit" | "Derive";
        TagSummary: {
            /** Format: int32 */
            id: number;
            name: string;
            tag_type: components["schemas"]["TagType"];
        };
        /** @enum {string} */
        TagType: "Descriptor" | "Genre" | "Movement" | "Scene";
        Tenure: {
            /** Format: int32 */
            join_year?: number | null;
            /** Format: int32 */
            leave_year?: number | null;
        };
        /** @enum {integer} */
        ThumbnailSize: 6 | 7 | 8 | 9 | 10 | 11;
        Track: {
            artists: components["schemas"]["RawArtistCredit"][];
            disc_index: number;
            display_title?: string | null;
            /** Format: int32 */
            duration?: number | null;
            /** Format: int32 */
            id?: number | null;
            /** Format: int32 */
            song_id: number;
            track_number?: string | null;
        };
        TrackInput: {
            artists: components["schemas"]["ArtistCredit"][];
            disc_index: number;
            display_title?: string | null;
            /** Format: int32 */
            duration?: number | null;
            /**
             * Format: int32
             * @description The ID of an existing track on this release, or `None` for a new track.
             */
            id?: number | null;
            /** Format: int32 */
            song_id: number;
            track_number?: string | null;
        };
        UnreadCount: {
            /** Format: int32 */
            count: number;
        };
        UpdateCorrectionRequest_NewArtist: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                /** @description List of id of artist aliases */
                aliases?: number[] | null;
                artist_type: components["schemas"]["ArtistType"];
                current_location?: null | components["schemas"]["Location"];
                dates?: null | components["schemas"]["DateRange"];
                links?: null | components["schemas"]["Links"];
                localized_names?: components["schemas"]["NewLocalizedName"][] | null;
                /** @description The groups an individual belongs to or the members of a group. */
                memberships?: components["schemas"]["NewMembership"][] | null;
                name: components["schemas"]["EntityIdent"];
                start_location?: null | components["schemas"]["Location"];
                /** @description Aliases without own page */
                text_aliases?: components["schemas"]["EntityIdent"][] | null;
            };
            description: string;
            /** Format: int64 */
            submission_id: number;
        };
        UpdateCorrectionRequest_NewCreditRole: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                description?: string | null;
                name: components["schemas"]["EntityIdent"];
                short_description?: string | null;
                super_roles?: number[] | null;
            };
            description: string;
            /** Format: int64 */
            submission_id: number;
        };
        UpdateCorrectionRequest_NewEvent: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                alternative_names?: components["schemas"]["EntityIdent"][] | null;
                dates?: null | components["schemas"]["EventDates"];
                description?: string | null;
                links?: null | components["schemas"]["Links"];
                location?: null | components["schemas"]["Location"];
                name: components["schemas"]["EntityIdent"];
                short_description?: string | null;
            };
            description: string;
            /** Format: int64 */
            submission_id: number;
        };
        UpdateCorrectionRequest_NewLabel: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                dates?: null | components["schemas"]["DateRange"];
                founders?: number[] | null;
                links?: null | components["schemas"]["Links"];
                localized_names?: components["schemas"]["NewLocalizedName"][] | null;
                name: components["schemas"]["EntityIdent"];
                search_terms?: string[] | null;
            };
            description: string;
            /** Format: int64 */
            submission_id: number;
        };
        UpdateCorrectionRequest_NewRelease: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                artists: components["schemas"]["ArtistCredit"][];
                catalog_numbers: components["schemas"]["CatalogNumberInput"][];
                credits: components["schemas"]["CreditInput"][];
                discs: components["schemas"]["DiscInput"][];
                links: components["schemas"]["Links"];
                localized_titles: components["schemas"]["NewLocalizedTitle"][];
                recording_period?: null | components["schemas"]["DateRange"];
                release_date?: null | components["schemas"]["DateWithPrecision"];
                release_events: number[];
                release_type: components["schemas"]["ReleaseType"];
                search_terms?: string[] | null;
                title: components["schemas"]["EntityIdent"];
                tracks: components["schemas"]["TrackInput"][];
            };
            description: string;
            /** Format: int64 */
            submission_id: number;
        };
        UpdateCorrectionRequest_NewSong: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                artists?: components["schemas"]["ArtistCredit"][] | null;
                credits?: components["schemas"]["NewSongCredit"][] | null;
                languages?: number[] | null;
                links?: null | components["schemas"]["Links"];
                localized_titles?: components["schemas"]["NewLocalizedName"][] | null;
                relations?: components["schemas"]["NewSongRelation"][] | null;
                search_terms?: string[] | null;
                title: components["schemas"]["EntityIdent"];
            };
            description: string;
            /** Format: int64 */
            submission_id: number;
        };
        UpdateCorrectionRequest_NewSongLyricsEdit: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                content: string;
                is_main: boolean;
            };
            description: string;
            /** Format: int64 */
            submission_id: number;
        };
        UpdateCorrectionRequest_NewTag: {
            baseline_snapshot: {
                [key: string]: unknown;
            };
            data: {
                alternative_names?: components["schemas"]["EntityIdent"][] | null;
                description?: string | null;
                name: components["schemas"]["EntityIdent"];
                relations?: components["schemas"]["NewTagRelation"][] | null;
                short_description?: string | null;
                type: components["schemas"]["TagType"];
            };
            description: string;
            /** Format: int64 */
            submission_id: number;
        };
        UploadAvatar: {
            /** Format: binary */
            data: string;
        };
        UploadProfileBanner: {
            /** Format: binary */
            data: string;
        };
        UserCollection: {
            description: string;
            /** Format: date-time */
            followed_at?: string | null;
            /** Format: int64 */
            follower_count: number;
            /** Format: int32 */
            id: number;
            is_following?: boolean | null;
            is_public: boolean;
            /** Format: int64 */
            item_count: number;
            name: string;
            owner: components["schemas"]["UserCollectionOwner"];
        };
        UserCollectionItem: {
            description?: string | null;
            /** Format: int32 */
            entity_id?: number | null;
            entity_type: components["schemas"]["EntityType"];
            /** Format: int32 */
            id: number;
        };
        /** @enum {string} */
        UserCollectionItemEntityType: "Artist" | "Label" | "Release" | "Song" | "Tag" | "Event";
        UserCollectionMutationRequest: {
            description: string;
            is_public: boolean;
            name: components["schemas"]["NonEmptyString"];
        };
        UserCollectionOwner: {
            avatar_url?: string | null;
            /** Format: int32 */
            id: number;
            name: string;
        };
        UserProfile: {
            /** @description Avatar object key. */
            avatar_url?: string | null;
            /** @description Banner object key. */
            banner_url?: string | null;
            bio?: string | null;
            /** Format: int32 */
            id: number;
            /** @description Whether the querist follows the user. Return `None` if querist is not signed in or it's querist's own profile */
            is_following?: boolean | null;
            /** Format: date-time */
            last_login: string;
            name: string;
            permissions?: components["schemas"]["Permission"][];
            roles?: components["schemas"]["UserRole"][];
            settings?: unknown;
            stats: components["schemas"]["UserProfileStats"];
        };
        UserProfileStats: {
            /** Format: int64 */
            edit_count: number;
            /** Format: int64 */
            vote_count: number;
        };
        UserRole: {
            /** Format: int32 */
            id: number;
            name: components["schemas"]["UserRoleEnum"];
        };
        /** @enum {string} */
        UserRoleEnum: "Admin" | "Moderator" | "User";
        UserSummary: {
            /** Format: int32 */
            id: number;
            name: string;
        };
        VerifyEmailRequest: {
            code: string;
            email: string;
        };
        VerifyResetCodeRequest: {
            code: string;
            email: string;
        };
        VerifyResetCodeResponse: {
            /** Format: date-time */
            key_expires_at: string;
            /** Format: int64 */
            key_expires_minutes: number;
        };
        VoteBody: {
            score: components["schemas"]["Score"];
            /** Format: int32 */
            tag_id: number;
        };
    };
    responses: never;
    parameters: never;
    requestBodies: never;
    headers: never;
    pathItems: never;
};
export type AlternativeName = components['schemas']['AlternativeName'];
export type Artist = components['schemas']['Artist'];
export type ArtistCommonFilter = components['schemas']['ArtistCommonFilter'];
export type ArtistCredit = components['schemas']['ArtistCredit'];
export type ArtistCredits = components['schemas']['ArtistCredits'];
export type ArtistCreditScope = components['schemas']['ArtistCreditScope'];
export type ArtistCreditSort = components['schemas']['ArtistCreditSort'];
export type ArtistListItem = components['schemas']['ArtistListItem'];
export type ArtistProfileImageFormData = components['schemas']['ArtistProfileImageFormData'];
export type ArtistSongCredit = components['schemas']['ArtistSongCredit'];
export type ArtistSongCreditRelease = components['schemas']['ArtistSongCreditRelease'];
export type ArtistSummary = components['schemas']['ArtistSummary'];
export type ArtistType = components['schemas']['ArtistType'];
export type AuthCredential = components['schemas']['AuthCredential'];
export type CatalogNumber = components['schemas']['CatalogNumber'];
export type CatalogNumberInput = components['schemas']['CatalogNumberInput'];
export type CollectionReference = components['schemas']['CollectionReference'];
export type Comment = components['schemas']['Comment'];
export type CommentAuthor = components['schemas']['CommentAuthor'];
export type CommentPage = components['schemas']['CommentPage'];
export type CommentPreview = components['schemas']['CommentPreview'];
export type CommentState = components['schemas']['CommentState'];
export type ConflictGroupArtistEditField = components['schemas']['ConflictGroup_ArtistEditField'];
export type ConflictGroupCreditRoleEditField = components['schemas']['ConflictGroup_CreditRoleEditField'];
export type ConflictGroupEventEditField = components['schemas']['ConflictGroup_EventEditField'];
export type ConflictGroupLabelEditField = components['schemas']['ConflictGroup_LabelEditField'];
export type ConflictGroupReleaseEditField = components['schemas']['ConflictGroup_ReleaseEditField'];
export type ConflictGroupSongEditField = components['schemas']['ConflictGroup_SongEditField'];
export type ConflictGroupSongLyricsEditField = components['schemas']['ConflictGroup_SongLyricsEditField'];
export type ConflictGroupTagEditField = components['schemas']['ConflictGroup_TagEditField'];
export type CorrectionDecision = components['schemas']['CorrectionDecision'];
export type CorrectionDetail = components['schemas']['CorrectionDetail'];
export type CorrectionDiff = components['schemas']['CorrectionDiff'];
export type CorrectionDiffEntry = components['schemas']['CorrectionDiffEntry'];
export type CorrectionEditData = components['schemas']['CorrectionEditData'];
export type CorrectionEditMode = components['schemas']['CorrectionEditMode'];
export type CorrectionEditReferences = components['schemas']['CorrectionEditReferences'];
export type CorrectionHistoryItem = components['schemas']['CorrectionHistoryItem'];
export type CorrectionMerge = components['schemas']['CorrectionMerge'];
export type CorrectionModerationAction = components['schemas']['CorrectionModerationAction'];
export type CorrectionParticipant = components['schemas']['CorrectionParticipant'];
export type CorrectionRole = components['schemas']['CorrectionRole'];
export type CorrectionSortField = components['schemas']['CorrectionSortField'];
export type CorrectionStatus = components['schemas']['CorrectionStatus'];
export type CorrectionSubmissionSummary = components['schemas']['CorrectionSubmissionSummary'];
export type CorrectionSubmitResult = components['schemas']['CorrectionSubmitResult'];
export type CorrectionType = components['schemas']['CorrectionType'];
export type CreateCorrectionRequestNewArtist = components['schemas']['CreateCorrectionRequest_NewArtist'];
export type CreateCorrectionRequestNewCreditRole = components['schemas']['CreateCorrectionRequest_NewCreditRole'];
export type CreateCorrectionRequestNewEvent = components['schemas']['CreateCorrectionRequest_NewEvent'];
export type CreateCorrectionRequestNewLabel = components['schemas']['CreateCorrectionRequest_NewLabel'];
export type CreateCorrectionRequestNewRelease = components['schemas']['CreateCorrectionRequest_NewRelease'];
export type CreateCorrectionRequestNewSong = components['schemas']['CreateCorrectionRequest_NewSong'];
export type CreateCorrectionRequestNewSongLyricsEdit = components['schemas']['CreateCorrectionRequest_NewSongLyricsEdit'];
export type CreateCorrectionRequestNewTag = components['schemas']['CreateCorrectionRequest_NewTag'];
export type CreateEntityCommentRequest = components['schemas']['CreateEntityCommentRequest'];
export type CreateUserCollectionItemRequest = components['schemas']['CreateUserCollectionItemRequest'];
export type Credit = components['schemas']['Credit'];
export type CreditedArtist = components['schemas']['CreditedArtist'];
export type CreditInput = components['schemas']['CreditInput'];
export type CreditRole = components['schemas']['CreditRole'];
export type CreditRoleRef = components['schemas']['CreditRoleRef'];
export type CreditRoleSummary = components['schemas']['CreditRoleSummary'];
export type CurrentImageMetadata = components['schemas']['CurrentImageMetadata'];
export type CursorResponseDiscography = components['schemas']['CursorResponse_Discography'];
export type CursorResponsePendingImageQueueItem = components['schemas']['CursorResponse_PendingImageQueueItem'];
export type CursorResponseSearchResultArtistListItem = components['schemas']['CursorResponse_SearchResult_ArtistListItem'];
export type CursorResponseSearchResultEventListItem = components['schemas']['CursorResponse_SearchResult_EventListItem'];
export type CursorResponseSearchResultLabelListItem = components['schemas']['CursorResponse_SearchResult_LabelListItem'];
export type CursorResponseSearchResultReleaseListItem = components['schemas']['CursorResponse_SearchResult_ReleaseListItem'];
export type CursorResponseSearchResultSongListing = components['schemas']['CursorResponse_SearchResult_SongListing'];
export type CursorResponseSearchResultTagListItem = components['schemas']['CursorResponse_SearchResult_TagListItem'];
export type CursorResponseTagAggregate = components['schemas']['CursorResponse_TagAggregate'];
export type CursorResponseUserImageQueueItem = components['schemas']['CursorResponse_UserImageQueueItem'];
export type DataCorrectionDiff = components['schemas']['Data_CorrectionDiff'];
export type DataCorrectionEditData = components['schemas']['Data_CorrectionEditData'];
export type DataCorrectionSubmitResult = components['schemas']['Data_CorrectionSubmitResult'];
export type DataI32 = components['schemas']['Data_i32'];
export type DataOptionCurrentImageMetadata = components['schemas']['Data_Option_CurrentImageMetadata'];
export type DataRatingSummary = components['schemas']['Data_RatingSummary'];
export type DataVecCorrectionDiffEntry = components['schemas']['Data_Vec_CorrectionDiffEntry'];
export type DataVecCorrectionHistoryItem = components['schemas']['Data_Vec_CorrectionHistoryItem'];
export type DataVecCorrectionSubmissionSummary = components['schemas']['Data_Vec_CorrectionSubmissionSummary'];
export type DataArtistCredits = components['schemas']['DataArtistCredits'];
export type DataComment = components['schemas']['DataComment'];
export type DataCommentPage = components['schemas']['DataCommentPage'];
export type DataCorrectionDetail = components['schemas']['DataCorrectionDetail'];
export type DataForgotPasswordResponse = components['schemas']['DataForgotPasswordResponse'];
export type DataHome = components['schemas']['DataHome'];
export type DataImageQueueDetail = components['schemas']['DataImageQueueDetail'];
export type DataInitDiscography = components['schemas']['DataInitDiscography'];
export type DataNotificationPage = components['schemas']['DataNotificationPage'];
export type DataOptionArtist = components['schemas']['DataOptionArtist'];
export type DataOptionCreditRole = components['schemas']['DataOptionCreditRole'];
export type DataOptionEvent = components['schemas']['DataOptionEvent'];
export type DataOptionLabel = components['schemas']['DataOptionLabel'];
export type DataOptionReleaseDetail = components['schemas']['DataOptionReleaseDetail'];
export type DataOptionSong = components['schemas']['DataOptionSong'];
export type DataOptionSongDetail = components['schemas']['DataOptionSongDetail'];
export type DataOptionSongLyrics = components['schemas']['DataOptionSongLyrics'];
export type DataOptionTag = components['schemas']['DataOptionTag'];
export type DataPageArtist = components['schemas']['DataPageArtist'];
export type DataPageEvent = components['schemas']['DataPageEvent'];
export type DataPageFollowedUserCollection = components['schemas']['DataPageFollowedUserCollection'];
export type DataPageLabel = components['schemas']['DataPageLabel'];
export type DataPageRelease = components['schemas']['DataPageRelease'];
export type DataPageSong = components['schemas']['DataPageSong'];
export type DataPageTag = components['schemas']['DataPageTag'];
export type DataPageUserCollection = components['schemas']['DataPageUserCollection'];
export type DataPageUserCollectionItemDetail = components['schemas']['DataPageUserCollectionItemDetail'];
export type DataPageUserSummary = components['schemas']['DataPageUserSummary'];
export type DataPaginatedAppearance = components['schemas']['DataPaginatedAppearance'];
export type DataPaginatedDiscography = components['schemas']['DataPaginatedDiscography'];
export type DataPaginatedPendingImageQueueItem = components['schemas']['DataPaginatedPendingImageQueueItem'];
export type DataPaginatedTagAggregate = components['schemas']['DataPaginatedTagAggregate'];
export type DataPaginatedUserImageQueueItem = components['schemas']['DataPaginatedUserImageQueueItem'];
export type DataPendingImageQueueCount = components['schemas']['DataPendingImageQueueCount'];
export type DataResendVerificationEmailResponse = components['schemas']['DataResendVerificationEmailResponse'];
export type DataSearchArtistPage = components['schemas']['DataSearchArtistPage'];
export type DataSearchEventPage = components['schemas']['DataSearchEventPage'];
export type DataSearchLabelPage = components['schemas']['DataSearchLabelPage'];
export type DataSearchReleasePage = components['schemas']['DataSearchReleasePage'];
export type DataSearchResponse = components['schemas']['DataSearchResponse'];
export type DataSearchSongPage = components['schemas']['DataSearchSongPage'];
export type DataSearchTagPage = components['schemas']['DataSearchTagPage'];
export type DataSignUpResponse = components['schemas']['DataSignUpResponse'];
export type DataSubscriptionStatus = components['schemas']['DataSubscriptionStatus'];
export type DataTagEntitiesPage = components['schemas']['DataTagEntitiesPage'];
export type DataUnreadCount = components['schemas']['DataUnreadCount'];
export type DataUserCollection = components['schemas']['DataUserCollection'];
export type DataUserCollectionItem = components['schemas']['DataUserCollectionItem'];
export type DataUserProfile = components['schemas']['DataUserProfile'];
export type DataUserRoles = components['schemas']['DataUserRoles'];
export type DataVecArtist = components['schemas']['DataVecArtist'];
export type DataVecCreditRoleSummary = components['schemas']['DataVecCreditRoleSummary'];
export type DataVecEditableUserRole = components['schemas']['DataVecEditableUserRole'];
export type DataVecEvent = components['schemas']['DataVecEvent'];
export type DataVecLabel = components['schemas']['DataVecLabel'];
export type DataVecLanguage = components['schemas']['DataVecLanguage'];
export type DataVecRelease = components['schemas']['DataVecRelease'];
export type DataVecSong = components['schemas']['DataVecSong'];
export type DataVecSongLyrics = components['schemas']['DataVecSongLyrics'];
export type DataVecTag = components['schemas']['DataVecTag'];
export type DataVecUserRole = components['schemas']['DataVecUserRole'];
export type DataVerifyResetCodeResponse = components['schemas']['DataVerifyResetCodeResponse'];
export type DatePrecision = components['schemas']['DatePrecision'];
export type DateRange = components['schemas']['DateRange'];
export type DateWithPrecision = components['schemas']['DateWithPrecision'];
export type DeleteVoteBody = components['schemas']['DeleteVoteBody'];
export type Disc = components['schemas']['Disc'];
export type DiscInput = components['schemas']['DiscInput'];
export type Discography = components['schemas']['Discography'];
export type EditableUserRole = components['schemas']['EditableUserRole'];
export type EditReferenceLanguage = components['schemas']['EditReference_Language'];
export type EditReferenceNamedReference = components['schemas']['EditReference_NamedReference'];
export type EditReferenceSongRef = components['schemas']['EditReference_SongRef'];
export type EntityCommentTarget = components['schemas']['EntityCommentTarget'];
export type EntityIdent = components['schemas']['EntityIdent'];
export type EntityMeta = components['schemas']['EntityMeta'];
export type EntitySummary = components['schemas']['EntitySummary'];
export type EntityType = components['schemas']['EntityType'];
export type EntityUserCollectionSort = components['schemas']['EntityUserCollectionSort'];
export type EntityUserCollectionTarget = components['schemas']['EntityUserCollectionTarget'];
export type Error = components['schemas']['Error'];
export type Event = components['schemas']['Event'];
export type EventDates = components['schemas']['EventDates'];
export type EventListItem = components['schemas']['EventListItem'];
export type EventSummary = components['schemas']['EventSummary'];
export type ForgotPasswordRequest = components['schemas']['ForgotPasswordRequest'];
export type ForgotPasswordResponse = components['schemas']['ForgotPasswordResponse'];
export type Home = components['schemas']['Home'];
export type HomeStatistics = components['schemas']['HomeStatistics'];
export type HttpUrl = components['schemas']['HttpUrl'];
export type ImageQueueAction = components['schemas']['ImageQueueAction'];
export type ImageQueueDetail = components['schemas']['ImageQueueDetail'];
export type ImageQueueListTarget = components['schemas']['ImageQueueListTarget'];
export type ImageQueueModerationAction = components['schemas']['ImageQueueModerationAction'];
export type ImageQueueStatus = components['schemas']['ImageQueueStatus'];
export type ImageQueueTarget = components['schemas']['ImageQueueTarget'];
export type ImageQueueType = components['schemas']['ImageQueueType'];
export type ImageSummary = components['schemas']['ImageSummary'];
export type InitDiscography = components['schemas']['InitDiscography'];
export type InvalidMembershipReference = components['schemas']['InvalidMembershipReference'];
export type InvalidReference = components['schemas']['InvalidReference'];
export type Label = components['schemas']['Label'];
export type LabelListItem = components['schemas']['LabelListItem'];
export type LabelSummary = components['schemas']['LabelSummary'];
export type Language = components['schemas']['Language'];
export type Links = components['schemas']['Links'];
export type LocalizedName = components['schemas']['LocalizedName'];
export type LocalizedTitle = components['schemas']['LocalizedTitle'];
export type Location = components['schemas']['Location'];
export type MarkReadRequest = components['schemas']['MarkReadRequest'];
export type MarkUnreadRequest = components['schemas']['MarkUnreadRequest'];
export type Membership = components['schemas']['Membership'];
export type MergedArtist = components['schemas']['MergedArtist'];
export type MergedCreditRole = components['schemas']['MergedCreditRole'];
export type MergedEvent = components['schemas']['MergedEvent'];
export type MergedLabel = components['schemas']['MergedLabel'];
export type MergedRelease = components['schemas']['MergedRelease'];
export type MergedSong = components['schemas']['MergedSong'];
export type MergedSongLyrics = components['schemas']['MergedSongLyrics'];
export type MergedTag = components['schemas']['MergedTag'];
export type Message = components['schemas']['Message'];
export type NewArtist = components['schemas']['NewArtist'];
export type NewCorrectionNewArtist = components['schemas']['NewCorrection_NewArtist'];
export type NewCorrectionNewCreditRole = components['schemas']['NewCorrection_NewCreditRole'];
export type NewCorrectionNewEvent = components['schemas']['NewCorrection_NewEvent'];
export type NewCorrectionNewLabel = components['schemas']['NewCorrection_NewLabel'];
export type NewCorrectionNewRelease = components['schemas']['NewCorrection_NewRelease'];
export type NewCorrectionNewSong = components['schemas']['NewCorrection_NewSong'];
export type NewCorrectionNewSongLyrics = components['schemas']['NewCorrection_NewSongLyrics'];
export type NewCorrectionNewTag = components['schemas']['NewCorrection_NewTag'];
export type NewCreditRole = components['schemas']['NewCreditRole'];
export type NewEvent = components['schemas']['NewEvent'];
export type NewLabel = components['schemas']['NewLabel'];
export type NewLocalizedName = components['schemas']['NewLocalizedName'];
export type NewLocalizedTitle = components['schemas']['NewLocalizedTitle'];
export type NewMembership = components['schemas']['NewMembership'];
export type NewRelease = components['schemas']['NewRelease'];
export type NewSong = components['schemas']['NewSong'];
export type NewSongCredit = components['schemas']['NewSongCredit'];
export type NewSongLyrics = components['schemas']['NewSongLyrics'];
export type NewSongLyricsEdit = components['schemas']['NewSongLyricsEdit'];
export type NewSongRelation = components['schemas']['NewSongRelation'];
export type NewTag = components['schemas']['NewTag'];
export type NewTagRelation = components['schemas']['NewTagRelation'];
export type NonBlankString = components['schemas']['NonBlankString'];
export type NonEmptyString = components['schemas']['NonEmptyString'];
export type NotificationBody = components['schemas']['NotificationBody'];
export type NotificationCategory = components['schemas']['NotificationCategory'];
export type NotificationCursor = components['schemas']['NotificationCursor'];
export type NotificationEntityKind = components['schemas']['NotificationEntityKind'];
export type NotificationImageType = components['schemas']['NotificationImageType'];
export type NotificationItem = components['schemas']['NotificationItem'];
export type NotificationPage = components['schemas']['NotificationPage'];
export type NotificationState = components['schemas']['NotificationState'];
export type PageResponseArtistListItem = components['schemas']['PageResponse_ArtistListItem'];
export type PageResponseEventListItem = components['schemas']['PageResponse_EventListItem'];
export type PageResponseFollowedUserCollection = components['schemas']['PageResponse_FollowedUserCollection'];
export type PageResponseLabelListItem = components['schemas']['PageResponse_LabelListItem'];
export type PageResponseReleaseListItem = components['schemas']['PageResponse_ReleaseListItem'];
export type PageResponseSongListing = components['schemas']['PageResponse_SongListing'];
export type PageResponseTagListItem = components['schemas']['PageResponse_TagListItem'];
export type PageResponseUserCollection = components['schemas']['PageResponse_UserCollection'];
export type PageResponseUserCollectionItemDetail = components['schemas']['PageResponse_UserCollectionItemDetail'];
export type PageResponseUserSummary = components['schemas']['PageResponse_UserSummary'];
export type PendingReview = components['schemas']['PendingReview'];
export type Permission = components['schemas']['Permission'];
export type PopularItems = components['schemas']['PopularItems'];
export type PreviewCorrectionRequest = components['schemas']['PreviewCorrectionRequest'];
export type Rating = components['schemas']['Rating'];
export type RatingSummary = components['schemas']['RatingSummary'];
export type RawArtistCredit = components['schemas']['RawArtistCredit'];
export type RawLocalizedName = components['schemas']['RawLocalizedName'];
export type RawLocalizedTitle = components['schemas']['RawLocalizedTitle'];
export type ReadAllRequest = components['schemas']['ReadAllRequest'];
export type ReferenceType = components['schemas']['ReferenceType'];
export type Release = components['schemas']['Release'];
export type ReleaseArtist = components['schemas']['ReleaseArtist'];
export type ReleaseCoverArtFormData = components['schemas']['ReleaseCoverArtFormData'];
export type ReleaseCredit = components['schemas']['ReleaseCredit'];
export type ReleaseDetail = components['schemas']['ReleaseDetail'];
export type ReleaseDisc = components['schemas']['ReleaseDisc'];
export type ReleaseListItem = components['schemas']['ReleaseListItem'];
export type ReleaseRef = components['schemas']['ReleaseRef'];
export type ReleaseSortField = components['schemas']['ReleaseSortField'];
export type ReleaseSummary = components['schemas']['ReleaseSummary'];
export type ReleaseTrack = components['schemas']['ReleaseTrack'];
export type ReleaseTrackPosition = components['schemas']['ReleaseTrackPosition'];
export type ReleaseType = components['schemas']['ReleaseType'];
export type ReorderUserCollectionItemsRequest = components['schemas']['ReorderUserCollectionItemsRequest'];
export type ResendVerificationEmailRequest = components['schemas']['ResendVerificationEmailRequest'];
export type ResendVerificationEmailResponse = components['schemas']['ResendVerificationEmailResponse'];
export type ResetPasswordRequest = components['schemas']['ResetPasswordRequest'];
export type ReviewIssue = components['schemas']['ReviewIssue'];
export type Score = components['schemas']['Score'];
export type SearchResponse = components['schemas']['SearchResponse'];
export type SetRatingRequest = components['schemas']['SetRatingRequest'];
export type SetUserRolesRequest = components['schemas']['SetUserRolesRequest'];
export type SignUpRequest = components['schemas']['SignUpRequest'];
export type SignUpResponse = components['schemas']['SignUpResponse'];
export type SimpleArtist = components['schemas']['SimpleArtist'];
export type SimpleEvent = components['schemas']['SimpleEvent'];
export type SimpleLabel = components['schemas']['SimpleLabel'];
export type Song = components['schemas']['Song'];
export type SongCredit = components['schemas']['SongCredit'];
export type SongDetail = components['schemas']['SongDetail'];
export type SongListing = components['schemas']['SongListing'];
export type SongLyrics = components['schemas']['SongLyrics'];
export type SongRef = components['schemas']['SongRef'];
export type SongRelation = components['schemas']['SongRelation'];
export type SongRelationDirection = components['schemas']['SongRelationDirection'];
export type SongRelationSummary = components['schemas']['SongRelationSummary'];
export type SongRelationType = components['schemas']['SongRelationType'];
export type SongRelease = components['schemas']['SongRelease'];
export type SongSummary = components['schemas']['SongSummary'];
export type SortDirection = components['schemas']['SortDirection'];
export type SubmissionConflict = components['schemas']['SubmissionConflict'];
export type SubmissionRef = components['schemas']['SubmissionRef'];
export type SubmissionValidationError = components['schemas']['SubmissionValidationError'];
export type SubscriptionStatus = components['schemas']['SubscriptionStatus'];
export type Tag = components['schemas']['Tag'];
export type TagAggregateVote = components['schemas']['TagAggregateVote'];
export type TagEntitiesPage = components['schemas']['TagEntitiesPage'];
export type TagListItem = components['schemas']['TagListItem'];
export type TagRef = components['schemas']['TagRef'];
export type TagRelation = components['schemas']['TagRelation'];
export type TagRelationType = components['schemas']['TagRelationType'];
export type TagSummary = components['schemas']['TagSummary'];
export type TagType = components['schemas']['TagType'];
export type Tenure = components['schemas']['Tenure'];
export type ThumbnailSize = components['schemas']['ThumbnailSize'];
export type Track = components['schemas']['Track'];
export type TrackInput = components['schemas']['TrackInput'];
export type UnreadCount = components['schemas']['UnreadCount'];
export type UpdateCorrectionRequestNewArtist = components['schemas']['UpdateCorrectionRequest_NewArtist'];
export type UpdateCorrectionRequestNewCreditRole = components['schemas']['UpdateCorrectionRequest_NewCreditRole'];
export type UpdateCorrectionRequestNewEvent = components['schemas']['UpdateCorrectionRequest_NewEvent'];
export type UpdateCorrectionRequestNewLabel = components['schemas']['UpdateCorrectionRequest_NewLabel'];
export type UpdateCorrectionRequestNewRelease = components['schemas']['UpdateCorrectionRequest_NewRelease'];
export type UpdateCorrectionRequestNewSong = components['schemas']['UpdateCorrectionRequest_NewSong'];
export type UpdateCorrectionRequestNewSongLyricsEdit = components['schemas']['UpdateCorrectionRequest_NewSongLyricsEdit'];
export type UpdateCorrectionRequestNewTag = components['schemas']['UpdateCorrectionRequest_NewTag'];
export type UploadAvatar = components['schemas']['UploadAvatar'];
export type UploadProfileBanner = components['schemas']['UploadProfileBanner'];
export type UserCollection = components['schemas']['UserCollection'];
export type UserCollectionItem = components['schemas']['UserCollectionItem'];
export type UserCollectionItemEntityType = components['schemas']['UserCollectionItemEntityType'];
export type UserCollectionMutationRequest = components['schemas']['UserCollectionMutationRequest'];
export type UserCollectionOwner = components['schemas']['UserCollectionOwner'];
export type UserProfile = components['schemas']['UserProfile'];
export type UserProfileStats = components['schemas']['UserProfileStats'];
export type UserRole = components['schemas']['UserRole'];
export type UserRoleEnum = components['schemas']['UserRoleEnum'];
export type UserSummary = components['schemas']['UserSummary'];
export type VerifyEmailRequest = components['schemas']['VerifyEmailRequest'];
export type VerifyResetCodeRequest = components['schemas']['VerifyResetCodeRequest'];
export type VerifyResetCodeResponse = components['schemas']['VerifyResetCodeResponse'];
export type VoteBody = components['schemas']['VoteBody'];
export type $defs = Record<string, never>;
export interface operations {
    entity_user_collections: {
        parameters: {
            query?: {
                limit?: number;
                page?: number;
                sort_by?: components["schemas"]["EntityUserCollectionSort"];
            };
            header?: never;
            path: {
                /** @description Entity type */
                entity_type: components["schemas"]["EntityUserCollectionTarget"];
                /** @description Entity id */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPageUserCollection"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    entity_corrections: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                entity_type: "artist" | "label" | "release" | "song" | "tag" | "event" | "song-lyrics" | "credit-role";
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_Vec_CorrectionHistoryItem"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    vote_tag: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                entity_type: "artist" | "release" | "song";
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["VoteBody"];
            };
        };
        responses: {
            /** @description Vote recorded */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Entity or tag not found */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    delete_vote: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                entity_type: "artist" | "release" | "song";
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["DeleteVoteBody"];
            };
        };
        responses: {
            /** @description Vote deleted */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    get_tags: {
        parameters: {
            query?: {
                cursor?: number;
                limit?: number;
            };
            header?: never;
            path: {
                entity_type: "artist" | "release" | "song";
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPaginatedTagAggregate"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    record_visit: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                entity_type: "release" | "artist" | "song";
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Visit recorded */
            204: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Entity not found */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_entity_comments: {
        parameters: {
            query?: {
                cursor?: number;
                limit?: number;
            };
            header?: never;
            path: {
                /** @description Target id */
                id: number;
                /** @description Comment target type */
                target_type: components["schemas"]["EntityCommentTarget"];
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataCommentPage"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    create_entity_comment: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Target id */
                id: number;
                /** @description Comment target type */
                target_type: components["schemas"]["EntityCommentTarget"];
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["CreateEntityCommentRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataComment"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    set_rating: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
                target_type: "release" | "song";
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["SetRatingRequest"];
            };
        };
        responses: {
            /** @description Rating updated */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_RatingSummary"];
                };
            };
            /** @description Rating target not found */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    set_user_roles: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["SetUserRolesRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataUserRoles"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    admin_users: {
        parameters: {
            query?: {
                keyword?: string | null;
                limit?: number;
                page?: number;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPageUserSummary"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_many_artist: {
        parameters: {
            query: {
                artist_type?: components["schemas"]["ArtistType"][];
                exclusion?: number[];
                keyword: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataVecArtist"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    create_artist: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["NewCorrection_NewArtist"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_artist_by_id: {
        parameters: {
            query?: {
                artist_type?: components["schemas"]["ArtistType"][];
                exclusion?: number[];
            };
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataOptionArtist"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    upsert_artist_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["CreateCorrectionRequest_NewArtist"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_artist_appearances: {
        parameters: {
            query: {
                cursor: number;
                limit: number;
            };
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPaginatedAppearance"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    update_artist_pending_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Pending correction id */
                correction_id: number;
                /** @description Artist id */
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["UpdateCorrectionRequest_NewArtist"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionConflict"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    get_artist_credits: {
        parameters: {
            query: {
                cursor?: string | null;
                limit: number;
                role_id?: number | null;
                scope?: components["schemas"]["ArtistCreditScope"];
                sort?: components["schemas"]["ArtistCreditSort"];
            };
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataArtistCredits"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_artist_discographies_by_type: {
        parameters: {
            query: {
                cursor: number;
                limit: number;
                release_type: components["schemas"]["ReleaseType"];
            };
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPaginatedDiscography"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_artist_discographies_init: {
        parameters: {
            query: {
                limit: number;
            };
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataInitDiscography"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    get_artist_profile_image_metadata: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_Option_CurrentImageMetadata"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    upload_artist_profile_image: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "multipart/form-data": components["schemas"]["ArtistProfileImageFormData"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_i32"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    explore_artist: {
        parameters: {
            query?: {
                artist_type?: components["schemas"]["ArtistType"][] | null;
                limit?: number;
                page?: number;
                sort_direction?: null | components["schemas"]["SortDirection"];
                sort_field?: null | components["schemas"]["CorrectionSortField"];
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPageArtist"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            500: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    upload_avatar: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "multipart/form-data": components["schemas"]["UploadAvatar"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    create_user_collection: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["UserCollectionMutationRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataUserCollection"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    user_collection_detail: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Collection id */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataUserCollection"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    update_user_collection: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Collection id */
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["UserCollectionMutationRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataUserCollection"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    delete_user_collection: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Collection id */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    user_collection_items: {
        parameters: {
            query?: {
                limit?: number;
                page?: number;
            };
            header?: never;
            path: {
                /** @description Collection id */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPageUserCollectionItemDetail"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    create_user_collection_item: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Collection id */
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["CreateUserCollectionItemRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataUserCollectionItem"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    delete_user_collection_item: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Collection id */
                id: number;
                /** @description Collection item id */
                item_id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    reorder_user_collection_items: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Collection id */
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["ReorderUserCollectionItemsRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    public_user_collections: {
        parameters: {
            query?: {
                limit?: number;
                page?: number;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPageUserCollection"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    search_user_collections: {
        parameters: {
            query: {
                keyword: components["schemas"]["NonEmptyString"];
                limit?: number;
                page?: number;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPageUserCollection"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    delete_comment: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Comment id */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    get_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataCorrectionDetail"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    moderate_correction: {
        parameters: {
            query: {
                decision: components["schemas"]["CorrectionDecision"];
                submission_id: number;
            };
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            403: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    get_correction_diff: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionDiff"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    get_correction_submissions: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_Vec_CorrectionSubmissionSummary"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    set_correction_subscription: {
        parameters: {
            query: {
                subscribed: boolean;
            };
            header?: never;
            path: {
                /** @description Correction id */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataSubscriptionStatus"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    compare_corrections: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id1: number;
                id2: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionDiff"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    get_correction_edit_data: {
        parameters: {
            query?: {
                correction_id?: number;
            };
            header?: never;
            path: {
                entity_id: number;
                entity_type: "artist" | "label" | "release" | "song" | "tag" | "event" | "song-lyrics" | "credit-role";
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionEditData"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    preview_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                entity_id: number;
                entity_type: "artist" | "label" | "release" | "song" | "tag" | "event" | "song-lyrics" | "credit-role";
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["PreviewCorrectionRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_Vec_CorrectionDiffEntry"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionConflict"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    create_credit_role: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["NewCorrection_NewCreditRole"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_credit_role_by_id: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataOptionCreditRole"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    upsert_credit_role_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["CreateCorrectionRequest_NewCreditRole"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    update_credit_role_pending_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Pending correction id */
                correction_id: number;
                /** @description Credit role id */
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["UpdateCorrectionRequest_NewCreditRole"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionConflict"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_many_credit_roles_summary: {
        parameters: {
            query: {
                keyword: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataVecCreditRoleSummary"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    editable_user_roles: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataVecEditableUserRole"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_event_by_keyword: {
        parameters: {
            query: {
                keyword: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataVecEvent"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    create_event: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["NewCorrection_NewEvent"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_event_by_id: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataOptionEvent"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    upsert_event_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["CreateCorrectionRequest_NewEvent"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    update_event_pending_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Pending correction id */
                correction_id: number;
                /** @description Event id */
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["UpdateCorrectionRequest_NewEvent"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionConflict"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    explore_event: {
        parameters: {
            query?: {
                limit?: number;
                page?: number;
                sort_direction?: null | components["schemas"]["SortDirection"];
                sort_field?: null | components["schemas"]["CorrectionSortField"];
                start_date_from?: string | null;
                start_date_to?: string | null;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPageEvent"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            500: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    forgot_password: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["ForgotPasswordRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataForgotPasswordResponse"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    health_check: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
        };
    };
    get_home: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataHome"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    pending_image_queue: {
        parameters: {
            query?: {
                cursor?: number;
                limit?: number;
                status?: null | components["schemas"]["ImageQueueStatus"];
                type?: null | components["schemas"]["ImageQueueType"];
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPaginatedPendingImageQueueItem"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    image_queue_detail: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataImageQueueDetail"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    moderate_image_queue: {
        parameters: {
            query: {
                action: components["schemas"]["ImageQueueAction"];
            };
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    set_image_queue_subscription: {
        parameters: {
            query: {
                subscribed: boolean;
            };
            header?: never;
            path: {
                /** @description Image queue id */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataSubscriptionStatus"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    pending_image_queue_count: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPendingImageQueueCount"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_label_by_keyword: {
        parameters: {
            query: {
                keyword: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataVecLabel"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    create_label: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["NewCorrection_NewLabel"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_label_by_id: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataOptionLabel"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    upsert_label_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["CreateCorrectionRequest_NewLabel"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    update_label_pending_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Pending correction id */
                correction_id: number;
                /** @description Label id */
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["UpdateCorrectionRequest_NewLabel"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionConflict"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    explore_label: {
        parameters: {
            query?: {
                founded_date_from?: string | null;
                founded_date_to?: string | null;
                is_dissolved?: boolean | null;
                limit?: number;
                page?: number;
                sort_direction?: null | components["schemas"]["SortDirection"];
                sort_field?: null | components["schemas"]["CorrectionSortField"];
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPageLabel"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            500: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    language_list: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataVecLanguage"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    list_notifications: {
        parameters: {
            query?: {
                category?: components["schemas"]["NotificationCategory"];
                cursor_before_inbox_seq?: string;
                cursor_snapshot_inbox_seq?: string;
                limit?: number;
                state?: components["schemas"]["NotificationState"];
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataNotificationPage"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    mark_read: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Notification id */
                notification_id: string;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["MarkReadRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    save_notification: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Notification id */
                notification_id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    unsave_notification: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Notification id */
                notification_id: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    mark_unread: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Notification id */
                notification_id: string;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["MarkUnreadRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    read_all: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["ReadAllRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    unread_count: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataUnreadCount"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    profile: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataUserProfile"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    upload_profile_banner: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "multipart/form-data": components["schemas"]["UploadProfileBanner"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    profile_with_name: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                name: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataUserProfile"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    follow_user: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                name: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    unfollow_user: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                name: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    profile_image_queue_with_name: {
        parameters: {
            query?: {
                cursor?: number;
                limit?: number;
            };
            header?: never;
            path: {
                name: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPaginatedUserImageQueueItem"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    update_bio: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "text/plain": string;
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    followed_user_collections: {
        parameters: {
            query?: {
                limit?: number;
                page?: number;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPageFollowedUserCollection"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    profile_image_queue: {
        parameters: {
            query?: {
                cursor?: number;
                limit?: number;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPaginatedUserImageQueueItem"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    get_image: {
        parameters: {
            query?: {
                /** @description The maximum edge is 2^size pixels. */
                size?: components["schemas"]["ThumbnailSize"];
                v?: number;
            };
            header?: never;
            path: {
                object_key: string;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            /** @description Original image or WebP thumbnail */
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Image has not changed */
            304: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Invalid size or image version */
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Image not found */
            404: {
                headers: {
                    [name: string]: unknown;
                };
                content?: never;
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_release_by_keyword: {
        parameters: {
            query: {
                keyword: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataVecRelease"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    create_release: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["NewCorrection_NewRelease"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_release_by_id: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataOptionReleaseDetail"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    update_release: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["CreateCorrectionRequest_NewRelease"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    update_release_pending_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Pending correction id */
                correction_id: number;
                /** @description Release id */
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["UpdateCorrectionRequest_NewRelease"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionConflict"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    get_release_cover_art_metadata: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_Option_CurrentImageMetadata"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    upload_release_cover_art: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "multipart/form-data": components["schemas"]["ReleaseCoverArtFormData"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_i32"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    explore_release: {
        parameters: {
            query?: {
                limit?: number;
                page?: number;
                release_type?: components["schemas"]["ReleaseType"][] | null;
                sort_direction?: null | components["schemas"]["SortDirection"];
                sort_field?: null | components["schemas"]["ReleaseSortField"];
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPageRelease"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            500: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    resend_verification_email: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["ResendVerificationEmailRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataResendVerificationEmailResponse"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    reset_password: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["ResetPasswordRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    search_all: {
        parameters: {
            query: {
                limit?: number | null;
                search_term: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataSearchResponse"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    search_artist: {
        parameters: {
            query: {
                /** @description Cursor is an offset for stable pagination in relevance ordering. */
                cursor?: number | null;
                limit?: number | null;
                search_term: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataSearchArtistPage"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    search_event: {
        parameters: {
            query: {
                /** @description Cursor is an offset for stable pagination in relevance ordering. */
                cursor?: number | null;
                limit?: number | null;
                search_term: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataSearchEventPage"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    search_label: {
        parameters: {
            query: {
                /** @description Cursor is an offset for stable pagination in relevance ordering. */
                cursor?: number | null;
                limit?: number | null;
                search_term: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataSearchLabelPage"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    search_release: {
        parameters: {
            query: {
                /** @description Cursor is an offset for stable pagination in relevance ordering. */
                cursor?: number | null;
                limit?: number | null;
                search_term: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataSearchReleasePage"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    search_song: {
        parameters: {
            query: {
                /** @description Cursor is an offset for stable pagination in relevance ordering. */
                cursor?: number | null;
                limit?: number | null;
                search_term: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataSearchSongPage"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    search_tag: {
        parameters: {
            query: {
                /** @description Cursor is an offset for stable pagination in relevance ordering. */
                cursor?: number | null;
                limit?: number | null;
                search_term: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataSearchTagPage"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    sign_in: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["AuthCredential"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataUserProfile"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    sign_out: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    sign_up: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["SignUpRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataSignUpResponse"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_song_by_keyword: {
        parameters: {
            query: {
                keyword: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataVecSong"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    create_song: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["NewCorrection_NewSong"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_one_song_lyrics: {
        parameters: {
            query: {
                language_id: number;
                song_id: number;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataOptionSongLyrics"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    create_song_lyrics: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["NewCorrection_NewSongLyrics"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_song_lyrics_by_id: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataOptionSongLyrics"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    update_song_lyrics: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["CreateCorrectionRequest_NewSongLyricsEdit"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    update_song_lyrics_pending_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Pending correction id */
                correction_id: number;
                /** @description Song lyrics id */
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["UpdateCorrectionRequest_NewSongLyricsEdit"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionConflict"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_many_song_lyrics: {
        parameters: {
            query: {
                song_id: number;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataVecSongLyrics"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_song_by_id: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataOptionSongDetail"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    update_song: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["CreateCorrectionRequest_NewSong"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_song_pending_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Pending correction id */
                correction_id: number;
                /** @description Song id */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataOptionSong"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    update_song_pending_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Pending correction id */
                correction_id: number;
                /** @description Song id */
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["UpdateCorrectionRequest_NewSong"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionConflict"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    explore_song: {
        parameters: {
            query?: {
                language_id?: number[] | null;
                limit?: number;
                page?: number;
                sort_direction?: null | components["schemas"]["SortDirection"];
                sort_field?: null | components["schemas"]["CorrectionSortField"];
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPageSong"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            500: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_tag_by_keyword: {
        parameters: {
            query: {
                keyword: string;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataVecTag"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    create_tag: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["NewCorrection_NewTag"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_tag_by_id: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataOptionTag"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    upsert_tag_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["CreateCorrectionRequest_NewTag"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    update_tag_pending_correction: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Pending correction id */
                correction_id: number;
                /** @description Tag id */
                id: number;
            };
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["UpdateCorrectionRequest_NewTag"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Data_CorrectionSubmitResult"];
                };
            };
            400: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionValidationError"];
                };
            };
            409: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["SubmissionConflict"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    find_tag_entities: {
        parameters: {
            query: {
                entity_type: "artist" | "release" | "song";
                limit?: number;
                page?: number;
                /** @description Defaults to popular. Release-date sorting is available for releases and songs. */
                sort_by?: null | ("popular" | "release_date");
            };
            header?: never;
            path: {
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataTagEntitiesPage"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            500: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    explore_tag: {
        parameters: {
            query?: {
                limit?: number;
                page?: number;
                sort_direction?: null | components["schemas"]["SortDirection"];
                sort_field?: null | components["schemas"]["CorrectionSortField"];
                tag_type?: components["schemas"]["TagType"][] | null;
            };
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPageTag"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            500: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    follow_user_collection: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Collection id */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    unfollow_user_collection: {
        parameters: {
            query?: never;
            header?: never;
            path: {
                /** @description Collection id */
                id: number;
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["Message"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    stream_user_events: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/event-stream": string;
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    user_roles: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataVecUserRole"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    user_collections: {
        parameters: {
            query?: {
                limit?: number;
                page?: number;
            };
            header?: never;
            path: {
                /** @description Username */
                username: components["schemas"]["NonEmptyString"];
            };
            cookie?: never;
        };
        requestBody?: never;
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataPageUserCollection"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    verify_email: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["VerifyEmailRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataUserProfile"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
    verify_reset_code: {
        parameters: {
            query?: never;
            header?: never;
            path?: never;
            cookie?: never;
        };
        requestBody: {
            content: {
                "application/json": components["schemas"]["VerifyResetCodeRequest"];
            };
        };
        responses: {
            200: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": components["schemas"]["DataVerifyResetCodeResponse"];
                };
            };
            /** @description Too Many Requests */
            429: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "text/plain": string;
                };
            };
            default: {
                headers: {
                    [name: string]: unknown;
                };
                content: {
                    "application/json": {
                        message: string;
                        /** @enum {string} */
                        status: "Err";
                    };
                    "text/plain": string;
                };
            };
        };
    };
}
export enum ApiPaths {
    set_user_roles = "/admin/user/{id}/roles",
    admin_users = "/admin/users",
    find_many_artist = "/artist",
    create_artist = "/artist",
    explore_artist = "/artist/explore",
    find_artist_by_id = "/artist/{id}",
    upsert_artist_correction = "/artist/{id}",
    find_artist_appearances = "/artist/{id}/appearances",
    update_artist_pending_correction = "/artist/{id}/correction/{correction_id}",
    get_artist_credits = "/artist/{id}/credits",
    find_artist_discographies_by_type = "/artist/{id}/discographies",
    find_artist_discographies_init = "/artist/{id}/discographies/init",
    get_artist_profile_image_metadata = "/artist/{id}/profile-image",
    upload_artist_profile_image = "/artist/{id}/profile-image",
    upload_avatar = "/avatar",
    create_user_collection = "/collection",
    user_collection_detail = "/collection/{id}",
    update_user_collection = "/collection/{id}",
    delete_user_collection = "/collection/{id}",
    user_collection_items = "/collection/{id}/items",
    create_user_collection_item = "/collection/{id}/items",
    reorder_user_collection_items = "/collection/{id}/items/reorder",
    delete_user_collection_item = "/collection/{id}/items/{item_id}",
    public_user_collections = "/collections/public",
    search_user_collections = "/collections/search",
    delete_comment = "/comment/{id}",
    get_correction_edit_data = "/correction/edit/{entity_type}/{entity_id}",
    preview_correction = "/correction/edit/{entity_type}/{entity_id}/preview",
    compare_corrections = "/correction/{id1}/compare/{id2}",
    get_correction = "/correction/{id}",
    moderate_correction = "/correction/{id}",
    get_correction_diff = "/correction/{id}/diff",
    get_correction_submissions = "/correction/{id}/submissions",
    set_correction_subscription = "/correction/{id}/subscription",
    create_credit_role = "/credit-role",
    find_many_credit_roles_summary = "/credit-role/summary",
    find_credit_role_by_id = "/credit-role/{id}",
    upsert_credit_role_correction = "/credit-role/{id}",
    update_credit_role_pending_correction = "/credit-role/{id}/correction/{correction_id}",
    editable_user_roles = "/editable-user-roles",
    find_event_by_keyword = "/event",
    create_event = "/event",
    explore_event = "/event/explore",
    find_event_by_id = "/event/{id}",
    upsert_event_correction = "/event/{id}",
    update_event_pending_correction = "/event/{id}/correction/{correction_id}",
    forgot_password = "/forgot-password",
    health_check = "/health_check",
    get_home = "/home",
    pending_image_queue = "/image-queue",
    pending_image_queue_count = "/image-queue/pending-count",
    image_queue_detail = "/image-queue/{id}",
    moderate_image_queue = "/image-queue/{id}",
    set_image_queue_subscription = "/image-queue/{id}/subscription",
    find_label_by_keyword = "/label",
    create_label = "/label",
    explore_label = "/label/explore",
    find_label_by_id = "/label/{id}",
    upsert_label_correction = "/label/{id}",
    update_label_pending_correction = "/label/{id}/correction/{correction_id}",
    language_list = "/languages",
    list_notifications = "/notifications",
    read_all = "/notifications/read-all",
    unread_count = "/notifications/unread-count",
    mark_read = "/notifications/{notification_id}/read",
    save_notification = "/notifications/{notification_id}/saved",
    unsave_notification = "/notifications/{notification_id}/saved",
    mark_unread = "/notifications/{notification_id}/unread",
    profile = "/profile",
    upload_profile_banner = "/profile-banner",
    update_bio = "/profile/bio",
    followed_user_collections = "/profile/followed-collections",
    profile_image_queue = "/profile/image-queue",
    profile_with_name = "/profile/{name}",
    follow_user = "/profile/{name}/follow",
    unfollow_user = "/profile/{name}/follow",
    profile_image_queue_with_name = "/profile/{name}/image-queue",
    get_image = "/public/image/{object_key}",
    find_release_by_keyword = "/release",
    create_release = "/release",
    explore_release = "/release/explore",
    find_release_by_id = "/release/{id}",
    update_release = "/release/{id}",
    update_release_pending_correction = "/release/{id}/correction/{correction_id}",
    get_release_cover_art_metadata = "/release/{id}/cover-art",
    upload_release_cover_art = "/release/{id}/cover-art",
    resend_verification_email = "/resend-verification-email",
    reset_password = "/reset-password",
    search_all = "/search",
    search_artist = "/search/artist",
    search_event = "/search/event",
    search_label = "/search/label",
    search_release = "/search/release",
    search_song = "/search/song",
    search_tag = "/search/tag",
    sign_in = "/sign-in",
    sign_out = "/sign-out",
    sign_up = "/sign-up",
    find_song_by_keyword = "/song",
    create_song = "/song",
    find_one_song_lyrics = "/song-lyrics",
    create_song_lyrics = "/song-lyrics",
    find_many_song_lyrics = "/song-lyrics/many",
    find_song_lyrics_by_id = "/song-lyrics/{id}",
    update_song_lyrics = "/song-lyrics/{id}",
    update_song_lyrics_pending_correction = "/song-lyrics/{id}/correction/{correction_id}",
    explore_song = "/song/explore",
    find_song_by_id = "/song/{id}",
    update_song = "/song/{id}",
    find_song_pending_correction = "/song/{id}/correction/{correction_id}",
    update_song_pending_correction = "/song/{id}/correction/{correction_id}",
    find_tag_by_keyword = "/tag",
    create_tag = "/tag",
    explore_tag = "/tag/explore",
    find_tag_by_id = "/tag/{id}",
    upsert_tag_correction = "/tag/{id}",
    update_tag_pending_correction = "/tag/{id}/correction/{correction_id}",
    find_tag_entities = "/tag/{id}/entities",
    follow_user_collection = "/user-collections/{id}/follow",
    unfollow_user_collection = "/user-collections/{id}/follow",
    stream_user_events = "/user-events/stream",
    user_roles = "/user-roles",
    user_collections = "/user/{username}/collections",
    verify_email = "/verify-email",
    verify_reset_code = "/verify-reset-code",
    entity_user_collections = "/{entity_type}/{id}/collections",
    entity_corrections = "/{entity_type}/{id}/corrections",
    vote_tag = "/{entity_type}/{id}/tag-vote",
    delete_vote = "/{entity_type}/{id}/tag-vote",
    get_tags = "/{entity_type}/{id}/tags",
    record_visit = "/{entity_type}/{id}/visit",
    find_entity_comments = "/{target_type}/{id}/comments",
    create_entity_comment = "/{target_type}/{id}/comments",
    set_rating = "/{target_type}/{id}/rating"
}
