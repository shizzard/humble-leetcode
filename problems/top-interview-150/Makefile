default:
	@echo "make new n={number} d={one-line-description}"

new:
	@test -n "$(n)" -a -n "$(d)"
	@echo "Creating solution crate for p$(n)-$(d)"
	@cargo new --lib p$(n)-$(d)
	@echo "Copying template"
	@cp .lib.rs.template p$(n)-$(d)/src/lib.rs
