# NEXORA Official Website - API Endpoint Inventory

## 1. Overview
This document inventories all API endpoints for the NEXORA Official Website and Developer Ecosystem Portal. Endpoints are categorized by authentication requirements and function.

## 2. Conventions
- All URLs are relative to `https://nexora.dev/api/`
- Responses use JSON:API format where applicable
- Error responses follow standard format: `{"error": {"message": "...", "code": "ERR_X"}}`
- Pagination uses `page[number]` and `page[size]` query parameters
- Filtering uses `filter[field]=value` syntax
- Sorting uses `sort[field]=direction` syntax

## 2.1 Public Endpoints (No Authentication)

### 2.1.1 Homepage
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| GET | `/` | Serve homepage HTML | HTML string |
| GET | `/api/health` | Health check | `{"status": "ok"}` |

### 2.1.2 Features
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| GET | `/api/features` | List verified capabilities | Array of feature objects |

### 2.1.3 Documentation
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| GET | `/api/documentation/categories` | List documentation categories | Array of category objects |

### 2.1.4 Downloads
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| GET | `/api/downloads/latest` | Latest release information | Release object |
| GET | `/api/downloads` | List all releases | Array of release objects |

### 2.1.5 Blog
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| GET | `/api/blog/posts` | List blog posts (published only) | Paginated array |
| GET | `/api/blog/posts/{id}` | Get single blog post | Blog post object |
| GET | `/api/blog/tags` | List all tags | Array of tag objects |
| GET | `/api/blog/categories` | List all categories | Array of category objects |

### 2.1.6 About
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| GET | `/api/about` | Get about page content | About object |

### 2.1.7 Contact
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| POST | `/api/contact` | Submit contact form | Success/error object |

### 2.1.8 Navigation
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| GET | `/api/navigation` | Get navigation structure | Navigation object |

## 2.2 Auth Required Endpoints

### 2.2.1 Authentication
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| POST | `/api/auth/register` | User registration | User object + token |
| POST | `/api/auth/login` | User login | Auth token + user object |
| POST | `/api/auth/logout` | User logout | Success status |
| POST | `/api/auth/refresh` | Refresh access token | New tokens |
| POST | `/api/auth/password-reset-request` | Request password reset | Success status |
| POST | `/api/auth/password-reset-confirm` | Reset password with token | New password confirmed |

### 2.2.2 User Profile
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| GET | `/api/user/profile` | Get current user profile | User profile object |
| PUT | `/api/user/profile` | Update user profile | Updated profile object |
| PUT | `/api/user/password` | Change user password | Success status |
| GET | `/api/user/sessions` | List user sessions | Array of session objects |
| POST | `/api/user/sessions/:id/revoke` | Revoke a session | Success status |

### 2.2.3 Email Management
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| POST | `/api/user/email/verify` | Send email verification | Success status |
| POST | `/api/user/email/verify-confirm` | Confirm email verification | Success status |
| POST | `/api/user/email/resend` | Resend verification email | Success status |

## 2.3 Admin Endpoints

### 2.3.1 Admin Authentication
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| POST | `/api/admin/login` | Admin login | Admin token |
| POST | `/api/admin/logout` | Admin logout | Success status |

### 2.3.2 User Management
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| GET | `/api/admin/users` | List all users | Paginated user list |
| GET | `/api/admin/users/{id}` | Get specific user | User detail object |
| PUT | `/api/admin/users/{id}` | Update user | Updated user object |
| DELETE | `/api/admin/users/{id}` | Delete/soft-delete user | Success status |
| GET | `/api/admin/users/{id}/permissions` | Get user permissions | Permission list |

### 2.3.3 Role Management
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| GET | `/api/admin/roles` | List all roles | Role list object |
| POST | `/api/admin/roles` | Create new role | Created role object |
| PUT | `/api/admin/roles/{id}` | Update role | Updated role object |
| DELETE | `/api/admin/roles/{id}` | Delete role | Success status |
| GET | `/api/admin/roles/{id}/permissions` | Get role permissions | Permission list |

### 2.3.3 Permissions
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| GET | `/api/admin/permissions` | List all permissions | Permission list |
| POST | `/api/admin/permissions` | Create new permission | Created permission object |
| PUT | `/api/admin/permissions/{id}` | Update permission | Updated permission object |
| DELETE | `/api/admin/permissions/{id}` | Delete permission | Success status |

### 2.3.4 Content Management
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| GET | `/api/admin/announcements` | List announcements | Paginated list |
| POST | `/api/admin/announcements` | Create announcement | Created announcement |
| PUT | `/api/admin/announcements/{id}` | Update announcement | Updated announcement |
| DELETE | `/api/admin/announcements/{id}` | Delete announcement | Success status |
| GET | `/api/admin/blog-posts` | List blog posts | Paginated list |
| POST | `/api/admin/blog-posts` | Create blog post | Created blog post |
| PUT | `/api/admin/blog-posts/{id}` | Update blog post | Updated blog post |
| DELETE | `/api/admin/blog-posts/{id}` | Delete blog post | Success status |

### 2.3.5 System Settings
| Method | Endpoint | Description | Response |
|--------|----------|-------------|----------|
| GET | `/api/admin/settings` | Get all settings | Settings object |
| PUT | `/api/admin/settings` | Update all settings | Updated settings object |

## 3. Error Response Format
```json
{
  "error": {
    "message": "Human-readable error description",
    "code": "ERR_VALIDATION",     // Error code
    "details": {                  // Optional field validation errors
      "field_name": ["Error message"]
    }
  }
}
```

### Common Error Codes:
- `ERR_VALIDATION` - 422 Validation failed
- `ERR_AUTHENTICATION` - 401 Authentication failed
- `ERR_AUTHORIZATION` - 403 Authorization failed
- `ERR_NOT_FOUND` - 404 Resource not found
- `ERR_CONFLICT` - 409 Resource conflict (duplicate email, etc.)
- `ERR_RATE_LIMIT` - 429 Too many requests

## 4. Rate Limiting
- **Public endpoints:** 100 requests/minute per IP
- **Auth endpoints:** 20 requests/minute per IP
- **Admin endpoints:** 60 requests/minute per IP
- **Exponential backoff:** After consecutive failures, wait time doubles

## 4. Pagination
Default pagination: `page[size]=20`, `page[number]=1`
- Maximum page size: 100
- Links in response: `first`, `prev`, `next`, `last`

## 5. Sorting
Default sort: `sort[field]=created_at:desc`
Supported fields depend on endpoint

## 6. Filtering
Standard filter format: `filter[field]=value`
Multiple filters: `filter[field1]=value1&filter[field2]=value2`
Supported fields depend on endpoint

---
*API Endpoint Inventory for NEXORA Official Website. Based on proposed architecture and authentication design.*