# NEXORA Official Website - Database ERD/Schema Proposal

## 1. Overview
This proposal outlines the normalized database schema required for the NEXORA Official Website and Developer Ecosystem Portal. The schema supports authentication, authorization, content management, and user profiles.

## 2. Entity Relationship Diagram (Conceptual)

```
┌─────────┐      ┌─────────┐      ┌─────────┐
│  users  │      │  roles   │      │permissions│
├─────────┤      ├─────────┤      ├───────────────┤
│ user_id │◄────►│ role_id  │◄────►│ role_id     │
│ username │      │ role_name │      │ permission_id│
│ email │      │ description │      │ permission_name│
│ password_hash││ is_verified ││ created_at ││ description │
│ is_verified ││ created_at ││ updated_at ││ created_at │
│ last_login ││ updated_at ││            ││ updated_at │
└─────────┘      └─────────┘      └───────────────┘
      │                  │                     │
      │                  │                     │
      ▼                  ▼                     ▼
┌─────────┐      ┌────────────┐      ┌─────────────────┐
│ user_roles│      │ role_permissions││ user_profiles   │
├─────────┤      ├──────────────┤│                 │
│ user_id  │      │ role_id      ││ profile_id      │
│ role_id  │      │ permission_id ││ user_id        │
└─────────┤      └──────────────┤│ avatar_url    │
          │              │ description ││ notification_│
          └────────────▶│ preferences ││ preferences   │
                        │ created_at   ││ created_at   │
                        │ updated_at   ││ updated_at   │
                        └──────────────┘│ deleted_at   │
                                      └──────────────┘

┌─────────────────────────────┐
│  announcements                │
├─────────────────────────────┤
│ announcement_id │ title │
│ author_id │ content │
│ is_published │ excerpt │
│ created_at │ published_at │
│ │ view_count │ │
└─────────────────────────────┘

┌─────────────────────────────┐
│  blog_posts                   │
├─────────────────────────────┤
│ post_id │ title │
│ author_id │ excerpt │
│ is_published │ │
│ created_at │ │
│ │ view_count │ │
└─────────────────────────────┘

┌─────────────────────────────┐
│  blog_post_tags               │
├─────────────────────────────┤
│ post_tag_id │ post_id │ tag_id │
└─────────────────────────────┘

┌─────────────────────────────┐
│  blog_tags                    │
├─────────────────────────────┤
│ tag_id │ name │
└─────────────────────────────┘

┌─────────────────────────────┐
│  blog_categories              │
├─────────────────────────────┤
│ category_id │ name │
└─────────────────────────────┘

┌─────────────────────────────┐
│  contact_messages             │
├─────────────────────────────┤
│ message_id │ name │
│ email │ subject │
│ message │ created_at │
│ status │ │
└─────────────────────────────┘

┌─────────────────────────────┐
│  support_tickets              │
├─────────────────────────────┤
│ ticket_id │ user_id │
│ title │ description │
│ status │ priority │
│ created_at │ │
│ resolved_at │ │
└─────────────────────────────┘

┌─────────────────────────────┐
│  support_replies              │
├─────────────────────────────┤
│ reply_id │ ticket_id │
│ user_id │ content │
│ created_at │ is_internal │
└─────────────────────────────┘

┌─────────────────────────────┐
│  site_settings                │
├─────────────────────────────┤
│ setting_id │ key │
│ value │ category │
│ updated_at │ │
└─────────────────────────────┘

┌─────────────────────────────┐
│  newsletter_subscribers       │
├─────────────────────────────┤
│ subscriber_id │ email │
│ is_active │ subscribed_at │
│ preference_category │ │
└─────────────────────────────┘
```

## 3. Detailed Table Designs

### 3.1 users Table
| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| user_id | SERIAL PRIMARY KEY | NOT NULL, UNIQUE | Primary key |
| username | VARCHAR(50) | NOT NULL, UNIQUE | User display name |
| email | VARCHAR(100) | NOT NULL, UNIQUE | Email address |
| password_hash | VARCHAR(255) | NOT NULL | Argon2id hash |
| role_id | INTEGER | FK → roles.role_id | Default: 3 (Registered User) |
| is_verified | BOOLEAN | DEFAULT false | Email verification status |
| verification_token | VARCHAR(255) | NULLable | Email verification token |
| verification_expires | TIMESTAMP | NULLable | Token expiration |
| password_reset_token | VARCHAR(255) | NULLable | Password reset token |
| password_reset_expires | TIMESTAMP | NULLable | Token expiration |
| last_login | TIMESTAMP | NULLable | Last login timestamp |
| failed_login_attempts | INTEGER | DEFAULT 0 | Login attempt counter |
| locked_until | TIMESTAMP | NULLable | Account lockout expiration |
| two_factor_secret | VARCHAR(255) | NULLable | 2FA secret |
| two_factor_recovery_codes | TEXT | NULLable | Encoded recovery codes |
| ip_last_login | INET | NULLable | IP address of last login |
| created_at | TIMESTAMP | DEFAULT now() | Account creation |
| updated_at | TIMESTAMP | DEFAULT now() | Last update |
| deleted_at | TIMESTAMP | NULLable | Soft delete timestamp |

### 3.2 roles Table
| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| role_id | SERIAL PRIMARY KEY | NOT NULL | Primary key |
| role_name | VARCHAR(30) | NOT NULL, UNIQUE | Role identifier |
| description | TEXT | NULLable | Role description |
| is_system | BOOLEAN | DEFAULT true | Cannot be deleted |
| created_at | TIMESTAMP | DEFAULT now() | Creation timestamp |
| updated_at | TIMESTAMP | DEFAULT now() | Last update |

### 3.2.1 Predefined Roles
| role_id | role_name | Description |
|---------|-----------|-------------|
| 1 | super_admin | Full system access, all permissions |
| 2 | administrator | Admin panel access, user management |
| 3 | developer | Developer portal access, examples |
| 4 | editor | Content editing capabilities |
| 5 | registered_user | Standard user, limited access |
| 6 | visitor | Public access only |

### 3.4 user_profiles Table
| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| profile_id | SERIAL PRIMARY KEY | NOT NULL | Primary key |
| user_id | INTEGER | FK → users.user_id, UNIQUE | Linked user |
| full_name | VARCHAR(100) | NULLable | User's full name |
| avatar_url | VARCHAR(255) | NULLable | Profile image URL |
| bio | TEXT | NULLable | User biography |
| notification_preferences | JSONB | DEFAULT '{}' | Notification settings |
| theme_preference | VARCHAR(20) | DEFAULT 'dark' | UI theme |
| locale | VARCHAR(10) | DEFAULT 'en' | Language locale |
| created_at | TIMESTAMP | DEFAULT now() | Profile creation |
| updated_at | TIMESTAMP | DEFAULT now() | Last update |

### 3.5 user_sessions Table
| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| session_id | VARCHAR(255) PRIMARY KEY | NOT NULL | Session identifier |
| user_id | INTEGER | FK → users.user_id, NOT NULL | Linked user |
| token | VARCHAR(255) | NOT NULL | Session token |
| expires_at | TIMESTAMP | NOT NULL | Expiration time |
| created_at | TIMESTAMP | DEFAULT now() | Creation |
| ip_address | INET | NULLable | connecting IP |
| user_agent | TEXT | NULLable | Browser agent string |
| revoked | BOOLEAN | DEFAULT false | Session revocation flag |

### 3.8 announcements Table
| Column | Type | Constraints | Description |
|--------|------|-------------|-------------|
| announcement_id | SERIAL PRIMARY KEY | NOT NULL | Primary key |
| title | VARCHAR(200) | NOT NULL | Announcement title |
| content | TEXT | NOT NULL | Announcement content |
| author_id | INTEGER | FK → users.user_id | Creator |
| is_published | BOOLEAN | DEFAULT false | Publication status |
| excerpt | VARCHAR(300) | NULLale | Summary excerpt |
| published_at | TIMESTAMP | NULLable | Publication timestamp |
| view_count | INTEGER | DEFAULT 0 | View counter |
| created_at | TIMESTAMP | DEFAULT now() | Creation |
| updated_at | TIMESTAMP | DEFAULT now() | Last update |

## 4. Indexes and Constraints Summary

### Unique Constraints:
- users.email (UNIQUE)
- users.username (UNIQUE)
- roles.role_name (UNIQUE)
- user_profiles.user_id (UNIQUE)

### Indexes:
- users(is_verified)
- users(role_id)
- users(failed_login_attempts)
- users(last_login)
- announcements(is_published)
- announcements(author_id)
- blog_posts(is_published)
- blog_posts(author_id)
- support_tickets(status)
- support_tickets(user_id)
- user_profiles(user_id)

### Foreign Keys:
- user_roles.role_id → roles.role_id (ON DELETE RESTRICT)
- user_roles.user_id → users.user_id (ON DELETE CASCADE)
- role_permissions.role_id → roles.role_id (ON DELETE CASCADE)
- role_permissions.permission_id → permissions.permission_id (ON DELETE CASCADE)
- user_profiles.user_id → users.user_id (ON DELETE CASCADE)
- support_tickets.user_id → users.user_id (ON DELETE SET NULL)
- blog_posts.author_id → users.user_id (ON DELETE SET NULL)

### Check Constraints:
- users.failed_login_attempts >= 0
- users.locked_until >= NOW() WHEN locked_until IS NOT NULL
- roles.is_system IN (true, false)
- users.is_verified IN (true, false)
- support_tickets.status IN ('open', 'in_progress', 'resolved', 'closed')

## 5. Migration Commands (Example using Knex.js)

```javascript
// 001_users.js
exports.up = function(knex) {
  return knex.schema.createTable('users', function(t) {
    t.increment('user_id').primary();
    t.string('username', 50).notNull().unique();
    t.string('email', 100).notNull().unique();
    t.string('password_hash', 255).notNull();
    t.integer('role_id').defaultTo(5).notNull(); // registered_user
    t.boolean('is_verified').defaultTo(false);
    t.string('verification_token', 255).null();
    t.timestamp('verification_expires');
    t.string('password_reset_token', 255).null();
    t.timestamp('password_reset_expires');
    t.timestamp('last_login');
    t.integer('failed_login_attempts').defaultTo(0);
    t.timestamp('locked_until');
    t.string('two_factor_secret', 255).null();
    t.text('two_factor_recovery_codes').null();
    t.inet('ip_last_login');
    t.timestamp('created_at').defaultTo(knex.fn.now());
    t.timestamp('updated_at').defaultTo(knex.fn.now());
    t.timestamp('deleted_at');
  });
  
  return knex.raw('CREATE INDEX idx_users_email ON users(email)');
  return knex.raw('CREATE INDEX idx_users_role ON users(role_id)');
};

exports.down = function(knex) {
  return knex.schema.dropTable('users');
};
```

## 6. Constraints and Business Rules

1. **Password Security:** Passwords must never be stored in plain text. Use Argon2id hash with recommended parameters (memory=64MB, time=3, parallelism=4) or bcrypt with cost factor 12+.

2. **Email Verification:** New accounts must have is_verified=false until verification token is validated. Unverified users have limited access (can view public pages only).

3. **Password Reset:** Password reset tokens must expire after 24 hours. Token must be single-use.

4. **Account Lockout:** After 5 failed login attempts, account locks for 30 minutes. Consecutive lockouts increase duration exponentially.

5. **Role Hierarchy:** Roles are hierarchical; higher role_id includes all permissions of lower role_id plus additional privileges.

6. **Soft Delete:** Users are soft-deleted (deleted_at set) rather than hard deleted. Admin can restore within 30 days.

7. **Profile Uniqueness:** Each user has exactly one profile. Profile update requires authentication as the user or an administrator.

8. **Session Security:** Session tokens must be regenerated on login, password change, and role update. Sessions expire after 30 days of inactivity.

9. **Email Uniqueness:** Email must be unique across all users. No two users may share the same email address.

10. **Username Uniqueness:** Username must be unique. Changes require availability check.

## 7. ERD Diagram (Mermaid Syntax)

```mermaid
erDiagram
    USERS ||--|| USER_PROFILES : one-to-one
    USERS ||--|| USER_ROLES : one-to-many
    USERS ||--|| USER_SESSIONS : one-to-many
    USERS ||--|| ANNOUNCEMENTS : created by
    USERS ||--|| BLOG_POSTS : authored by
    ROLES ||--|| USER_ROLES : many-to-many
    ROLES ||--|| ROLE_PERMISSIONS : one-to-many
    PERMISSIONS ||--|| ROLE_PERMISSIONS : many-to-many
    ANNOUNCEMENTS ||--|| BLOG_POSTS : related content
    BLOG_POSTS ||--|| BLOG_POST_TAGS : one-to-many
    BLOG_TAGS ||--|| BLOG_POST_TAGS : many-to-many
    CONTACT_MESSAGES ||--|| USERS : optional author
    SUPPORT_TICKETS ||--|| USERS : reported by
    SUPPORT_TICKETS ||--|| SUPPORT_REPLIES : one-to-many
    SITE_SETTINGS ||--|| ANNOUNCEMENTS : related
    NEWSLETTER_SUBSCRIBERS ||--|| USERS : optional sign-up
```

## 7. Database Implementation Priority

### Phase 1 (Initial):
- users, roles, user_profiles tables
- Authentication system tables (verification_tokens, password_reset_tokens)
- Basic indexes and constraints

### Phase 2 (Content):
- announcements, blog_posts, blog_tags, blog_post_tags tables
- contact_messages table

### Phase 3 (Support):
- support_tickets, support_replies tables

### Phase 3 (Community):
- newsletter_subscribers table

---
*ERD Proposal for NEXORA Official Website. Schema designed for scalability, security, and maintainability.*